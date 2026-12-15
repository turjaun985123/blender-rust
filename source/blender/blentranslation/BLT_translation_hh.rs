//! Translation entry points and the registry of all i18n contexts.
//!
//! Every context used anywhere in the UI must be defined here, so a
//! context is never reused for two different things and their number
//! stays bounded. Contexts must not be longer than `BKE_ST_MAXNAME - 1`.
//! The lookup/gating logic lives in `intern/blt_translation.cc`.

pub const ORIGINAL_PATH: &str = "source/blender/blentranslation/BLT_translation.hh";
pub const ORIGINAL_LINES: u32 = 250;
pub const STATUS: &str = "written";

/// Gettext text domain for the application catalog.
pub const TEXT_DOMAIN_NAME: &str = "blender";

/// Which user-visible category a string belongs to; each category can
/// be enabled independently in preferences (`USER_TR_*` flags).
/// - `Iface`: buttons/labels in windows, panels, menus.
/// - `Tooltip`: popup tooltips on hover.
/// - `Report`: longer UI information such as error messages.
/// - `NewDataname`: names of newly created user data (objects, meshes).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TranslateCategory {
    Iface,
    Tooltip,
    Report,
    NewDataname,
}

impl TranslateCategory {
    pub const ALL: [TranslateCategory; 4] = [
        TranslateCategory::Iface,
        TranslateCategory::Tooltip,
        TranslateCategory::Report,
        TranslateCategory::NewDataname,
    ];
    /// Preference flag bit (`eUserpref_Translation_Flags` in DNA).
    pub fn user_flag(self) -> u32 {
        match self {
            TranslateCategory::Tooltip => 1 << 0,
            TranslateCategory::Iface => 1 << 1,
            TranslateCategory::Report => 1 << 2,
            TranslateCategory::NewDataname => 1 << 8,
        }
    }
}

/// Translation-marker macros (`N_`/`CTX_N_`) are identity functions at
/// runtime; they only tell the i18n extraction tools a string is
/// translatable. `BLT_I18N_MSGID_MULTI_CTXT` likewise only marks one
/// msgid as used under several contexts (at most 16 per call upstream).
pub const fn n_(msgid: &str) -> &str { msgid }
pub const fn ctx_n_<'a>(_context: &str, msgid: &'a str) -> &'a str { msgid }
pub const MAX_MULTI_CTXT_PER_CALL: usize = 16;

// ---- Context registry (data) -------------------------------------------
// NOTE: the void string "" is also interpreted as the default context,
// and detection uses only the first character, so no other context may
// start with the same character as the bpy/RNA default marker "*".

/// Default, void context (NULL upstream; distinct from `""` at catalog level).
pub const BLT_I18NCONTEXT_DEFAULT: Option<&str> = None;
pub const BLT_I18NCONTEXT_DEFAULT_BPYRNA: &str = "*";
pub const BLT_I18NCONTEXT_OPERATOR_DEFAULT: &str = "Operator";
pub const BLT_I18NCONTEXT_UI_EVENTS: &str = "UI_Events_KeyMaps";
pub const BLT_I18NCONTEXT_PLURAL: &str = "Plural";
pub const BLT_I18NCONTEXT_COUNTABLE: &str = "Countable";
pub const BLT_I18NCONTEXT_NO_TRANSLATION: &str = "Do not translate";
pub const BLT_I18NCONTEXT_ID_ACTION: &str = "Action";
pub const BLT_I18NCONTEXT_ID_ANIMATION: &str = "Animation";
pub const BLT_I18NCONTEXT_ID_ARMATURE: &str = "Armature";
pub const BLT_I18NCONTEXT_ID_BRUSH: &str = "Brush";
pub const BLT_I18NCONTEXT_ID_CACHEFILE: &str = "CacheFile";
pub const BLT_I18NCONTEXT_ID_CAMERA: &str = "Camera";
pub const BLT_I18NCONTEXT_ID_COLLECTION: &str = "Collection";
pub const BLT_I18NCONTEXT_ID_CURVES: &str = "Curves";
pub const BLT_I18NCONTEXT_ID_CURVE_LEGACY: &str = "Curve";
pub const BLT_I18NCONTEXT_ID_DYNAMIC_OVERRIDE: &str = "DynamicOverride";
pub const BLT_I18NCONTEXT_ID_FREESTYLELINESTYLE: &str = "FreestyleLineStyle";
pub const BLT_I18NCONTEXT_ID_GPENCIL: &str = "GPencil";
pub const BLT_I18NCONTEXT_ID_ID: &str = "ID";
pub const BLT_I18NCONTEXT_ID_IMAGE: &str = "Image";
pub const BLT_I18NCONTEXT_ID_LATTICE: &str = "Lattice";
pub const BLT_I18NCONTEXT_ID_LIBRARY: &str = "Library";
pub const BLT_I18NCONTEXT_ID_LIGHT: &str = "Light";
pub const BLT_I18NCONTEXT_ID_LIGHTPROBE: &str = "LightProbe";
pub const BLT_I18NCONTEXT_ID_MASK: &str = "Mask";
pub const BLT_I18NCONTEXT_ID_MATERIAL: &str = "Material";
pub const BLT_I18NCONTEXT_ID_MESH: &str = "Mesh";
pub const BLT_I18NCONTEXT_ID_METABALL: &str = "Metaball";
pub const BLT_I18NCONTEXT_ID_MOVIECLIP: &str = "MovieClip";
pub const BLT_I18NCONTEXT_ID_NODETREE: &str = "NodeTree";
pub const BLT_I18NCONTEXT_ID_OBJECT: &str = "Object";
pub const BLT_I18NCONTEXT_ID_PAINTCURVE: &str = "PaintCurve";
pub const BLT_I18NCONTEXT_ID_PALETTE: &str = "Palette";
pub const BLT_I18NCONTEXT_ID_PARTICLESETTINGS: &str = "ParticleSettings";
pub const BLT_I18NCONTEXT_ID_POINTCLOUD: &str = "PointCloud";
pub const BLT_I18NCONTEXT_ID_SCENE: &str = "Scene";
pub const BLT_I18NCONTEXT_ID_SCREEN: &str = "Screen";
pub const BLT_I18NCONTEXT_ID_SEQUENCE: &str = "Sequence";
pub const BLT_I18NCONTEXT_ID_SHAPEKEY: &str = "Key";
pub const BLT_I18NCONTEXT_ID_SIMULATION: &str = "Simulation";
pub const BLT_I18NCONTEXT_ID_SOUND: &str = "Sound";
pub const BLT_I18NCONTEXT_ID_SPEAKER: &str = "Speaker";
pub const BLT_I18NCONTEXT_ID_TEXT: &str = "Text";
pub const BLT_I18NCONTEXT_ID_TEXTURE: &str = "Texture";
pub const BLT_I18NCONTEXT_ID_VFONT: &str = "VFont";
pub const BLT_I18NCONTEXT_ID_VOLUME: &str = "Volume";
pub const BLT_I18NCONTEXT_ID_WINDOWMANAGER: &str = "WindowManager";
pub const BLT_I18NCONTEXT_ID_WORKSPACE: &str = "WorkSpace";
pub const BLT_I18NCONTEXT_ID_WORLD: &str = "World";
pub const BLT_I18NCONTEXT_EDITOR_FILEBROWSER: &str = "File browser";
pub const BLT_I18NCONTEXT_EDITOR_PREFERENCES: &str = "Preferences";
pub const BLT_I18NCONTEXT_EDITOR_PYTHON_CONSOLE: &str = "Python console";
pub const BLT_I18NCONTEXT_EDITOR_VIEW3D: &str = "View3D";
pub const BLT_I18NCONTEXT_AMOUNT: &str = "Amount";
pub const BLT_I18NCONTEXT_COLOR: &str = "Color";
pub const BLT_I18NCONTEXT_COLOR_MANAGEMENT: &str = "Color Management";
pub const BLT_I18NCONTEXT_CONSTRAINT: &str = "Constraint";
pub const BLT_I18NCONTEXT_MODIFIER: &str = "Modifier";
pub const BLT_I18NCONTEXT_NAVIGATION: &str = "Navigation";
pub const BLT_I18NCONTEXT_RENDER_LAYER: &str = "Render Layer";
pub const BLT_I18NCONTEXT_TIME: &str = "Time";
pub const BLT_I18NCONTEXT_UNIT: &str = "Unit";

/// Helper row for the Python `bpy.app.i18n` object: C macro name,
/// Python id, and the context value (`None` for the NULL default).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct I18nContextsDescriptor {
    pub c_id: &'static str,
    pub py_id: &'static str,
    pub value: Option<&'static str>,
}

/// All contexts, in descriptor order (terminated by a null row upstream).
/// Note: `BLT_I18NCONTEXT_ID_ANIMATION` is defined above but, as
/// upstream, has no descriptor row.
pub const BLT_I18NCONTEXTS_DESC: &[I18nContextsDescriptor] = &[
    I18nContextsDescriptor { c_id: "BLT_I18NCONTEXT_DEFAULT", py_id: "default_real", value: None },
    I18nContextsDescriptor { c_id: "BLT_I18NCONTEXT_DEFAULT_BPYRNA", py_id: "default", value: Some("*") },
    I18nContextsDescriptor { c_id: "BLT_I18NCONTEXT_OPERATOR_DEFAULT", py_id: "operator_default", value: Some("Operator") },
    I18nContextsDescriptor { c_id: "BLT_I18NCONTEXT_UI_EVENTS", py_id: "ui_events_keymaps", value: Some("UI_Events_KeyMaps") },
    I18nContextsDescriptor { c_id: "BLT_I18NCONTEXT_PLURAL", py_id: "plural", value: Some("Plural") },
    I18nContextsDescriptor { c_id: "BLT_I18NCONTEXT_COUNTABLE", py_id: "countable", value: Some("Countable") },
    I18nContextsDescriptor { c_id: "BLT_I18NCONTEXT_ID_ACTION", py_id: "id_action", value: Some("Action") },
    I18nContextsDescriptor { c_id: "BLT_I18NCONTEXT_ID_ARMATURE", py_id: "id_armature", value: Some("Armature") },
    I18nContextsDescriptor { c_id: "BLT_I18NCONTEXT_NO_TRANSLATION", py_id: "no_translation", value: Some("Do not translate") },
    I18nContextsDescriptor { c_id: "BLT_I18NCONTEXT_ID_BRUSH", py_id: "id_brush", value: Some("Brush") },
    I18nContextsDescriptor { c_id: "BLT_I18NCONTEXT_ID_CACHEFILE", py_id: "id_cachefile", value: Some("CacheFile") },
    I18nContextsDescriptor { c_id: "BLT_I18NCONTEXT_ID_CAMERA", py_id: "id_camera", value: Some("Camera") },
    I18nContextsDescriptor { c_id: "BLT_I18NCONTEXT_ID_COLLECTION", py_id: "id_collection", value: Some("Collection") },
    I18nContextsDescriptor { c_id: "BLT_I18NCONTEXT_ID_CURVES", py_id: "id_curves", value: Some("Curves") },
    I18nContextsDescriptor { c_id: "BLT_I18NCONTEXT_ID_CURVE_LEGACY", py_id: "id_curve", value: Some("Curve") },
    I18nContextsDescriptor { c_id: "BLT_I18NCONTEXT_ID_DYNAMIC_OVERRIDE", py_id: "id_dynamic_override", value: Some("DynamicOverride") },
    I18nContextsDescriptor { c_id: "BLT_I18NCONTEXT_ID_FREESTYLELINESTYLE", py_id: "id_fs_linestyle", value: Some("FreestyleLineStyle") },
    I18nContextsDescriptor { c_id: "BLT_I18NCONTEXT_ID_GPENCIL", py_id: "id_gpencil", value: Some("GPencil") },
    I18nContextsDescriptor { c_id: "BLT_I18NCONTEXT_ID_ID", py_id: "id_id", value: Some("ID") },
    I18nContextsDescriptor { c_id: "BLT_I18NCONTEXT_ID_IMAGE", py_id: "id_image", value: Some("Image") },
    I18nContextsDescriptor { c_id: "BLT_I18NCONTEXT_ID_LATTICE", py_id: "id_lattice", value: Some("Lattice") },
    I18nContextsDescriptor { c_id: "BLT_I18NCONTEXT_ID_LIBRARY", py_id: "id_library", value: Some("Library") },
    I18nContextsDescriptor { c_id: "BLT_I18NCONTEXT_ID_LIGHT", py_id: "id_light", value: Some("Light") },
    I18nContextsDescriptor { c_id: "BLT_I18NCONTEXT_ID_LIGHTPROBE", py_id: "id_lightprobe", value: Some("LightProbe") },
    I18nContextsDescriptor { c_id: "BLT_I18NCONTEXT_ID_MASK", py_id: "id_mask", value: Some("Mask") },
    I18nContextsDescriptor { c_id: "BLT_I18NCONTEXT_ID_MATERIAL", py_id: "id_material", value: Some("Material") },
    I18nContextsDescriptor { c_id: "BLT_I18NCONTEXT_ID_MESH", py_id: "id_mesh", value: Some("Mesh") },
    I18nContextsDescriptor { c_id: "BLT_I18NCONTEXT_ID_METABALL", py_id: "id_metaball", value: Some("Metaball") },
    I18nContextsDescriptor { c_id: "BLT_I18NCONTEXT_ID_MOVIECLIP", py_id: "id_movieclip", value: Some("MovieClip") },
    I18nContextsDescriptor { c_id: "BLT_I18NCONTEXT_ID_NODETREE", py_id: "id_nodetree", value: Some("NodeTree") },
    I18nContextsDescriptor { c_id: "BLT_I18NCONTEXT_ID_OBJECT", py_id: "id_object", value: Some("Object") },
    I18nContextsDescriptor { c_id: "BLT_I18NCONTEXT_ID_PAINTCURVE", py_id: "id_paintcurve", value: Some("PaintCurve") },
    I18nContextsDescriptor { c_id: "BLT_I18NCONTEXT_ID_PALETTE", py_id: "id_palette", value: Some("Palette") },
    I18nContextsDescriptor { c_id: "BLT_I18NCONTEXT_ID_PARTICLESETTINGS", py_id: "id_particlesettings", value: Some("ParticleSettings") },
    I18nContextsDescriptor { c_id: "BLT_I18NCONTEXT_ID_POINTCLOUD", py_id: "id_pointcloud", value: Some("PointCloud") },
    I18nContextsDescriptor { c_id: "BLT_I18NCONTEXT_ID_SCENE", py_id: "id_scene", value: Some("Scene") },
    I18nContextsDescriptor { c_id: "BLT_I18NCONTEXT_ID_SCREEN", py_id: "id_screen", value: Some("Screen") },
    I18nContextsDescriptor { c_id: "BLT_I18NCONTEXT_ID_SEQUENCE", py_id: "id_sequence", value: Some("Sequence") },
    I18nContextsDescriptor { c_id: "BLT_I18NCONTEXT_ID_SHAPEKEY", py_id: "id_shapekey", value: Some("Key") },
    I18nContextsDescriptor { c_id: "BLT_I18NCONTEXT_ID_SIMULATION", py_id: "id_simulation", value: Some("Simulation") },
    I18nContextsDescriptor { c_id: "BLT_I18NCONTEXT_ID_SOUND", py_id: "id_sound", value: Some("Sound") },
    I18nContextsDescriptor { c_id: "BLT_I18NCONTEXT_ID_SPEAKER", py_id: "id_speaker", value: Some("Speaker") },
    I18nContextsDescriptor { c_id: "BLT_I18NCONTEXT_ID_TEXT", py_id: "id_text", value: Some("Text") },
    I18nContextsDescriptor { c_id: "BLT_I18NCONTEXT_ID_TEXTURE", py_id: "id_texture", value: Some("Texture") },
    I18nContextsDescriptor { c_id: "BLT_I18NCONTEXT_ID_VFONT", py_id: "id_vfont", value: Some("VFont") },
    I18nContextsDescriptor { c_id: "BLT_I18NCONTEXT_ID_VOLUME", py_id: "id_volume", value: Some("Volume") },
    I18nContextsDescriptor { c_id: "BLT_I18NCONTEXT_ID_WINDOWMANAGER", py_id: "id_windowmanager", value: Some("WindowManager") },
    I18nContextsDescriptor { c_id: "BLT_I18NCONTEXT_ID_WORKSPACE", py_id: "id_workspace", value: Some("WorkSpace") },
    I18nContextsDescriptor { c_id: "BLT_I18NCONTEXT_ID_WORLD", py_id: "id_world", value: Some("World") },
    I18nContextsDescriptor { c_id: "BLT_I18NCONTEXT_EDITOR_FILEBROWSER", py_id: "editor_filebrowser", value: Some("File browser") },
    I18nContextsDescriptor { c_id: "BLT_I18NCONTEXT_EDITOR_PYTHON_CONSOLE", py_id: "editor_python_console", value: Some("Python console") },
    I18nContextsDescriptor { c_id: "BLT_I18NCONTEXT_EDITOR_PREFERENCES", py_id: "editor_preferences", value: Some("Preferences") },
    I18nContextsDescriptor { c_id: "BLT_I18NCONTEXT_EDITOR_VIEW3D", py_id: "editor_view3d", value: Some("View3D") },
    I18nContextsDescriptor { c_id: "BLT_I18NCONTEXT_AMOUNT", py_id: "amount", value: Some("Amount") },
    I18nContextsDescriptor { c_id: "BLT_I18NCONTEXT_COLOR", py_id: "color", value: Some("Color") },
    I18nContextsDescriptor { c_id: "BLT_I18NCONTEXT_COLOR_MANAGEMENT", py_id: "color_management", value: Some("Color Management") },
    I18nContextsDescriptor { c_id: "BLT_I18NCONTEXT_CONSTRAINT", py_id: "constraint", value: Some("Constraint") },
    I18nContextsDescriptor { c_id: "BLT_I18NCONTEXT_MODIFIER", py_id: "modifier", value: Some("Modifier") },
    I18nContextsDescriptor { c_id: "BLT_I18NCONTEXT_NAVIGATION", py_id: "navigation", value: Some("Navigation") },
    I18nContextsDescriptor { c_id: "BLT_I18NCONTEXT_RENDER_LAYER", py_id: "render_layer", value: Some("Render Layer") },
    I18nContextsDescriptor { c_id: "BLT_I18NCONTEXT_TIME", py_id: "time", value: Some("Time") },
    I18nContextsDescriptor { c_id: "BLT_I18NCONTEXT_UNIT", py_id: "unit", value: Some("Unit") },
];

pub fn descriptor_by_py_id(py_id: &str) -> Option<&'static I18nContextsDescriptor> {
    BLT_I18NCONTEXTS_DESC.iter().find(|d| d.py_id == py_id)
}

pub fn descriptor_by_value(value: Option<&str>) -> Option<&'static I18nContextsDescriptor> {
    BLT_I18NCONTEXTS_DESC.iter().find(|d| d.value == value)
}

/// Contexts must fit `BKE_ST_MAXNAME - 1`; the longest registered one
/// is a useful sanity bound for new entries.
pub fn longest_context_len() -> usize {
    BLT_I18NCONTEXTS_DESC.iter().filter_map(|d| d.value).map(str::len).max().unwrap_or(0)
}

/// The declared lookup functions as a trait. `pgettext` is the raw
/// catalog lookup (falling back to Python-registered translations);
/// the `translate_do*` family additionally honours the per-category
/// preference gates and the main-thread restriction.
pub trait TranslationApi {
    fn is_default_context(&self, msgctxt: &str) -> bool;
    fn pgettext<'a>(&'a self, msgctxt: &str, msgid: &'a str) -> &'a str;
    fn translate(&self) -> bool;
    fn translate_enabled(&self, category: TranslateCategory) -> bool;
    fn translate_do<'a>(&'a self, msgctxt: &str, msgid: &'a str) -> &'a str;
    fn translate_do_category<'a>(
        &'a self,
        category: TranslateCategory,
        msgctxt: &str,
        msgid: &'a str,
    ) -> &'a str;
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn registry_is_consistent() {
        // Unique py ids and unique non-null values.
        let py: HashSet<_> = BLT_I18NCONTEXTS_DESC.iter().map(|d| d.py_id).collect();
        assert_eq!(py.len(), BLT_I18NCONTEXTS_DESC.len());
        let vals: HashSet<_> = BLT_I18NCONTEXTS_DESC.iter().filter_map(|d| d.value).collect();
        assert_eq!(vals.len(), BLT_I18NCONTEXTS_DESC.iter().filter(|d| d.value.is_some()).count());
        // Only the real default has a null value.
        assert_eq!(BLT_I18NCONTEXTS_DESC.iter().filter(|d| d.value.is_none()).count(), 1);
        assert_eq!(descriptor_by_py_id("default_real").unwrap().value, None);
        assert_eq!(descriptor_by_py_id("default").unwrap().value, Some("*"));
        assert_eq!(descriptor_by_value(Some("Object")).unwrap().py_id, "id_object");
        assert!(longest_context_len() < 64);
    }

    #[test]
    fn markers_and_flags() {
        assert_eq!(n_("Cube"), "Cube");
        assert_eq!(ctx_n_(BLT_I18NCONTEXT_ID_OBJECT, "Cube"), "Cube");
        assert_eq!(TranslateCategory::Iface.user_flag(), 1 << 1);
        assert_eq!(TEXT_DOMAIN_NAME, "blender");
    }
}

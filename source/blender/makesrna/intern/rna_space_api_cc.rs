//! Port of `source/blender/makesrna/intern/rna_space_api.cc`.
//!
//! Struct/property/function definitions and enum tables are transcribed
//! from the upstream builder calls; runtime accessors are implemented
//! over local stand-in types in the second half of the file.

pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_space_api.cc";
pub const ORIGINAL_LINES: usize = 276;
pub const STATUS: &str = "written-partial: view-matrix recalculation, text cursor lookup and file-list deselection modelled locally or recorded as events; visibility toggle properties expanded by object_type_visibility_properties(); icon constants kept symbolic";

/// One RNA enum entry: value, identifier, icon name, label, description.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EnumItem {
    pub value: i64,
    pub identifier: &'static str,
    pub icon: &'static str,
    pub name: &'static str,
    pub description: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PropKind {
    Bool,
    Int,
    Float,
    String,
    Enum,
    Pointer,
    Collection,
    FloatArray,
    IntArray,
}

/// RNA struct definition as registered by the upstream `rna_def_*` code.
/// Owners written as `<helper>` are property groups a helper registers on
/// several structs; see the expansion notes in this file.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StructDef {
    pub name: &'static str,
    pub base: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    pub sdna: &'static str,
    pub options: &'static str,
}

/// RNA property (or function parameter) definition with its metadata.
/// `options` carries the remaining builder flags verbatim
/// (editable/animatable/required/no_deg_update/...).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PropertyDef {
    pub owner: &'static str,
    pub identifier: &'static str,
    pub kind: PropKind,
    pub subtype: &'static str,
    pub array_len: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    pub sdna: &'static str,
    pub range: Option<(f64, f64)>,
    pub soft_range: Option<(f64, f64)>,
    pub step: &'static str,
    pub precision: &'static str,
    pub default: &'static str,
    pub update: &'static str,
    pub funcs: &'static str,
    pub items: &'static str,
    pub struct_type: &'static str,
    pub options: &'static str,
}

/// RNA function definition with its parameters.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FunctionDef {
    pub owner: &'static str,
    pub identifier: &'static str,
    pub callback: &'static str,
    pub description: &'static str,
    pub options: &'static str,
    pub params: &'static [PropertyDef],
}

pub fn find_struct(name: &str) -> Option<&'static StructDef> {
    STRUCTS.iter().find(|s| s.name == name)
}

pub fn find_property(owner: &str, identifier: &str) -> Option<&'static PropertyDef> {
    PROPERTIES.iter().find(|p| p.owner == owner && p.identifier == identifier)
}

pub fn properties_of(owner: &str) -> Vec<&'static PropertyDef> {
    PROPERTIES.iter().filter(|p| p.owner == owner).collect()
}

pub fn enum_by_identifier(items: &'static [EnumItem], identifier: &str) -> Option<&'static EnumItem> {
    items.iter().find(|i| i.identifier == identifier)
}

pub fn enum_by_value(items: &'static [EnumItem], value: i64) -> Option<&'static EnumItem> {
    items.iter().find(|i| i.value == value && !i.identifier.is_empty())
}

/// Clamp a numeric value to a property's hard range, if it has one.
pub fn clamp_to_range(prop: &PropertyDef, value: f64) -> f64 {
    match prop.range {
        Some((lo, hi)) => value.clamp(lo, hi),
        None => value,
    }
}

pub const STRUCTS: &[StructDef] = &[
];

pub const PROPERTIES: &[PropertyDef] = &[
];

const PARAMS_1: &[PropertyDef] = &[
    PropertyDef { owner: "SpaceNodeEditor::cursor_location_from_region", identifier: "x", kind: PropKind::Int, subtype: "", array_len: "", label: "x", description: "Region x coordinate", sdna: "", range: Some((1.0, 3.0)), soft_range: Some((-10000.0, 10000.0)), step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "", options: "required()" },
    PropertyDef { owner: "SpaceNodeEditor::cursor_location_from_region", identifier: "y", kind: PropKind::Int, subtype: "", array_len: "", label: "y", description: "Region y coordinate", sdna: "", range: Some((1.0, 3.0)), soft_range: Some((-10000.0, 10000.0)), step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "", options: "required()" },
];
const PARAMS_2: &[PropertyDef] = &[
    PropertyDef { owner: "SpaceTextEditor::region_location_from_cursor", identifier: "line", kind: PropKind::Int, subtype: "", array_len: "", label: "Line", description: "Line index", sdna: "", range: Some((1.0, 3.0)), soft_range: Some((0.0, 3.0)), step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "", options: "required()" },
    PropertyDef { owner: "SpaceTextEditor::region_location_from_cursor", identifier: "column", kind: PropKind::Int, subtype: "", array_len: "", label: "Column", description: "Column index", sdna: "", range: Some((1.0, 3.0)), soft_range: Some((0.0, 3.0)), step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "", options: "required()" },
    PropertyDef { owner: "SpaceTextEditor::region_location_from_cursor", identifier: "result", kind: PropKind::IntArray, subtype: "", array_len: "2", label: "", description: "Region coordinates", sdna: "", range: Some((-1.0, 3.0)), soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "", options: "function_output()" },
];
const PARAMS_3: &[PropertyDef] = &[
    PropertyDef { owner: "SpaceFileBrowser::activate_asset_by_id", identifier: "id_to_activate", kind: PropKind::Pointer, subtype: "", array_len: "", label: "", description: "", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "ID", options: "required()" },
    PropertyDef { owner: "SpaceFileBrowser::activate_asset_by_id", identifier: "deferred", kind: PropKind::Bool, subtype: "", array_len: "", label: "", description: "Whether to activate the ID immediately (false) or after the file browser refreshes (true)", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "", options: "" },
];
const PARAMS_4: &[PropertyDef] = &[
    PropertyDef { owner: "SpaceFileBrowser::activate_file_by_relative_path", identifier: "relative_path", kind: PropKind::String, subtype: "PROP_FILEPATH", array_len: "", label: "", description: "", sdna: "", range: None, soft_range: None, step: "", precision: "", default: "", update: "", funcs: "", items: "", struct_type: "", options: "" },
];
pub const FUNCTIONS: &[FunctionDef] = &[
    FunctionDef { owner: "RegionView3D", identifier: "update", callback: "rna_RegionView3D_update", description: "Recalculate the view matrices", options: "use_self_id(); use_context()", params: &[] },
    FunctionDef { owner: "SpaceNodeEditor", identifier: "cursor_location_from_region", callback: "rna_SpaceNodeEditor_cursor_location_from_region", description: "Set the cursor location using region coordinates", options: "use_context()", params: PARAMS_1 },
    FunctionDef { owner: "SpaceTextEditor", identifier: "region_location_from_cursor", callback: "rna_SpaceTextEditor_region_location_from_cursor", description: "Retrieve the region position from the given line and character position", options: "use_self_id()", params: PARAMS_2 },
    FunctionDef { owner: "SpaceFileBrowser", identifier: "activate_asset_by_id", callback: "ED_fileselect_activate_by_id", description: "Activate and select the asset entry that represents the given ID", options: "", params: PARAMS_3 },
    FunctionDef { owner: "SpaceFileBrowser", identifier: "activate_file_by_relative_path", callback: "ED_fileselect_activate_by_relpath", description: "Set active file and add to selection based on relative path to current File Browser directory", options: "", params: PARAMS_4 },
    FunctionDef { owner: "SpaceFileBrowser", identifier: "deselect_all", callback: "rna_FileBrowser_deselect_all", description: "Deselect all files", options: "use_reports()", params: &[] },
];

// ---------------------------------------------------------------------------
// Local stand-in model + accessor logic ported from the runtime half.
// Context/window/file-list side effects are recorded as events.
// ---------------------------------------------------------------------------

/// Object types backing the visibility toggles (DNA object type values).
pub mod object_type {
    pub const MESH: i32 = 1;
    pub const CURVES_LEGACY: i32 = 2;
    pub const SURF: i32 = 3;
    pub const FONT: i32 = 4;
    pub const MBALL: i32 = 5;
    pub const LAMP: i32 = 10;
    pub const CAMERA: i32 = 11;
    pub const SPEAKER: i32 = 12;
    pub const LIGHTPROBE: i32 = 13;
    pub const LATTICE: i32 = 22;
    pub const ARMATURE: i32 = 25;
    pub const CURVES: i32 = 27;
    pub const POINTCLOUD: i32 = 28;
    pub const VOLUME: i32 = 29;
    pub const GREASE_PENCIL: i32 = 30;
}

/// Icon choice returned by `rna_object_type_visibility_icon_get_common`,
/// expressed relative to the icon constants the C++ code adds offsets to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VisibilityIcon {
    /// `ICON_VIS_SEL_11 + (view << 1) + select`.
    VisSel { view_hidden: bool, select_hidden: bool },
    HideOn,
    HideOff,
}

pub fn object_type_visibility_icon(
    exclude_viewport: i32,
    exclude_select: Option<i32>,
) -> VisibilityIcon {
    let view_value = exclude_viewport != 0;
    if let Some(select_mask) = exclude_select {
        // Selection bits already hidden from the viewport do not count.
        let select_value = select_mask & !exclude_viewport != 0;
        return VisibilityIcon::VisSel { view_hidden: view_value, select_hidden: select_value };
    }
    if view_value { VisibilityIcon::HideOn } else { VisibilityIcon::HideOff }
}

/// One row of the table driving `rna_def_object_type_visibility_flags_common`.
#[derive(Debug, Clone, Copy)]
pub struct VisibilityFlagInfo {
    pub name: &'static str,
    pub type_mask: i32,
    pub identifiers: [&'static str; 2],
    pub descriptions: [&'static str; 2],
}

pub const VISIBILITY_FLAG_INFO: &[VisibilityFlagInfo] = &[
    VisibilityFlagInfo { name: "Mesh", type_mask: 1 << object_type::MESH, identifiers: ["show_object_viewport_mesh", "show_object_select_mesh"], descriptions: ["Show mesh objects", "Allow selection of mesh objects"] },
    VisibilityFlagInfo { name: "Curve", type_mask: 1 << object_type::CURVES_LEGACY, identifiers: ["show_object_viewport_curve", "show_object_select_curve"], descriptions: ["Show curves", "Allow selection of curves"] },
    VisibilityFlagInfo { name: "Surface", type_mask: 1 << object_type::SURF, identifiers: ["show_object_viewport_surf", "show_object_select_surf"], descriptions: ["Show surfaces", "Allow selection of surfaces"] },
    VisibilityFlagInfo { name: "Meta", type_mask: 1 << object_type::MBALL, identifiers: ["show_object_viewport_meta", "show_object_select_meta"], descriptions: ["Show metaballs", "Allow selection of metaballs"] },
    VisibilityFlagInfo { name: "Font", type_mask: 1 << object_type::FONT, identifiers: ["show_object_viewport_font", "show_object_select_font"], descriptions: ["Show text objects", "Allow selection of text objects"] },
    VisibilityFlagInfo { name: "Hair Curves", type_mask: 1 << object_type::CURVES, identifiers: ["show_object_viewport_curves", "show_object_select_curves"], descriptions: ["Show hair curves", "Allow selection of hair curves"] },
    VisibilityFlagInfo { name: "Point Cloud", type_mask: 1 << object_type::POINTCLOUD, identifiers: ["show_object_viewport_pointcloud", "show_object_select_pointcloud"], descriptions: ["Show point clouds", "Allow selection of point clouds"] },
    VisibilityFlagInfo { name: "Volume", type_mask: 1 << object_type::VOLUME, identifiers: ["show_object_viewport_volume", "show_object_select_volume"], descriptions: ["Show volumes", "Allow selection of volumes"] },
    VisibilityFlagInfo { name: "Armature", type_mask: 1 << object_type::ARMATURE, identifiers: ["show_object_viewport_armature", "show_object_select_armature"], descriptions: ["Show armatures", "Allow selection of armatures"] },
    VisibilityFlagInfo { name: "Lattice", type_mask: 1 << object_type::LATTICE, identifiers: ["show_object_viewport_lattice", "show_object_select_lattice"], descriptions: ["Show lattices", "Allow selection of lattices"] },
    VisibilityFlagInfo { name: "Empty", type_mask: 1 << 0, identifiers: ["show_object_viewport_empty", "show_object_select_empty"], descriptions: ["Show empties", "Allow selection of empties"] },
    VisibilityFlagInfo { name: "Grease Pencil", type_mask: 1 << object_type::GREASE_PENCIL, identifiers: ["show_object_viewport_grease_pencil", "show_object_select_grease_pencil"], descriptions: ["Show Grease Pencil objects", "Allow selection of Grease Pencil objects"] },
    VisibilityFlagInfo { name: "Camera", type_mask: 1 << object_type::CAMERA, identifiers: ["show_object_viewport_camera", "show_object_select_camera"], descriptions: ["Show cameras", "Allow selection of cameras"] },
    VisibilityFlagInfo { name: "Light", type_mask: 1 << object_type::LAMP, identifiers: ["show_object_viewport_light", "show_object_select_light"], descriptions: ["Show lights", "Allow selection of lights"] },
    VisibilityFlagInfo { name: "Speaker", type_mask: 1 << object_type::SPEAKER, identifiers: ["show_object_viewport_speaker", "show_object_select_speaker"], descriptions: ["Show speakers", "Allow selection of speakers"] },
    VisibilityFlagInfo { name: "Light Probe", type_mask: 1 << object_type::LIGHTPROBE, identifiers: ["show_object_viewport_light_probe", "show_object_select_light_probe"], descriptions: ["Show light probes", "Allow selection of light probes"] },
];

/// The two DNA mask members the toggles invert (`sdna_negative`).
pub const VISIBILITY_MASK_MEMBERS: [&str; 2] =
    ["object_type_exclude_viewport", "object_type_exclude_select"];

/// Expand the loop in `rna_def_object_type_visibility_flags_common` into the
/// 32 boolean property definitions it registers on the given owner struct.
pub fn object_type_visibility_properties(owner: &'static str, noteflag: &'static str, update_func: &'static str) -> Vec<PropertyDef> {
    let mut out = Vec::new();
    for mask_index in 0..2 {
        for info in VISIBILITY_FLAG_INFO {
            out.push(PropertyDef {
                owner,
                identifier: info.identifiers[mask_index],
                kind: PropKind::Bool,
                subtype: "",
                array_len: "",
                label: info.name,
                description: info.descriptions[mask_index],
                sdna: VISIBILITY_MASK_MEMBERS[mask_index],
                range: None,
                soft_range: None,
                step: "",
                precision: "",
                default: "",
                update: update_func,
                funcs: "",
                items: "",
                struct_type: "",
                options: noteflag,
            });
        }
    }
    out
}

/// Read/write one visibility toggle against an exclude mask (inverted bit).
pub fn visibility_toggle_get(exclude_mask: i32, info: &VisibilityFlagInfo) -> bool {
    exclude_mask & info.type_mask == 0
}
pub fn visibility_toggle_set(exclude_mask: &mut i32, info: &VisibilityFlagInfo, show: bool) {
    if show { *exclude_mask &= !info.type_mask } else { *exclude_mask |= info.type_mask }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SpaceApiEvent {
    ViewMatrixUpdate,
    FileDeselectAll,
}

/// `rna_RegionView3D_update`: only fires for a 3D-view area whose screen is
/// the active screen of some window.
pub fn region_view3d_update(area_is_view3d: bool, screen_is_active: bool) -> Vec<SpaceApiEvent> {
    if area_is_view3d && screen_is_active { vec![SpaceApiEvent::ViewMatrixUpdate] } else { Vec::new() }
}

/// `rna_SpaceTextEditor_region_location_from_cursor`: failure yields (-1, -1);
/// a missing area leaves the result untouched (`None` here).
pub fn text_region_location_from_cursor(
    area_found: bool,
    located: Option<[i32; 2]>,
) -> Option<[i32; 2]> {
    if !area_found {
        return None;
    }
    Some(located.unwrap_or([-1, -1]))
}

#[derive(Debug, Clone, Default)]
pub struct FileBrowser {
    pub files_initialized: bool,
    pub selected: Vec<String>,
    pub events: Vec<SpaceApiEvent>,
}

impl FileBrowser {
    /// `rna_FileBrowser_deselect_all`.
    pub fn deselect_all(&mut self) -> Result<(), &'static str> {
        if !self.files_initialized {
            return Err("Uninitialized file-list");
        }
        self.selected.clear();
        self.events.push(SpaceApiEvent::FileDeselectAll);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn icon_logic() {
        assert_eq!(object_type_visibility_icon(0, None), VisibilityIcon::HideOff);
        assert_eq!(object_type_visibility_icon(2, None), VisibilityIcon::HideOn);
        // Select bit hidden by viewport mask is ignored.
        assert_eq!(
            object_type_visibility_icon(0b10, Some(0b10)),
            VisibilityIcon::VisSel { view_hidden: true, select_hidden: false }
        );
        assert_eq!(
            object_type_visibility_icon(0, Some(0b10)),
            VisibilityIcon::VisSel { view_hidden: false, select_hidden: true }
        );
    }

    #[test]
    fn visibility_properties_expand() {
        let props = object_type_visibility_properties("SpaceView3D", "NC_SPACE", "rna_Space_view3d_update");
        assert_eq!(props.len(), 32);
        assert_eq!(props[0].identifier, "show_object_viewport_mesh");
        assert_eq!(props[16].identifier, "show_object_select_mesh");
        let mut mask = 0;
        visibility_toggle_set(&mut mask, &VISIBILITY_FLAG_INFO[0], false);
        assert!(!visibility_toggle_get(mask, &VISIBILITY_FLAG_INFO[0]));
    }

    #[test]
    fn file_browser_and_text() {
        let mut browser = FileBrowser::default();
        assert_eq!(browser.deselect_all(), Err("Uninitialized file-list"));
        browser.files_initialized = true;
        browser.selected.push("a.blend".into());
        assert_eq!(browser.deselect_all(), Ok(()));
        assert!(browser.selected.is_empty());
        assert_eq!(text_region_location_from_cursor(true, None), Some([-1, -1]));
        assert_eq!(text_region_location_from_cursor(false, Some([1, 2])), None);
    }

    #[test]
    fn metadata_present() {
        assert_eq!(FUNCTIONS.len(), 6);
        assert!(FUNCTIONS.iter().any(|f| f.identifier == "deselect_all"));
    }
}

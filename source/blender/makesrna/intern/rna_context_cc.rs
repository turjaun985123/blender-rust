//! RNA `Context` struct: read-only window-manager and data accessors.
//!
//! Every property is a getter over the live `bContext`; here the context
//! is a local model holding optional handles (names/ids) for each slot,
//! and the getters reproduce the upstream resolution rules, including the
//! sequencer tool-settings special case and the view-3D-only region data.

pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_context.cc";
pub const ORIGINAL_LINES: usize = 367;
pub const STATUS: &str = "written-partial: live bContext/CTX_* accessors and evaluated-depsgraph creation are modelled as stored handles; no window manager, Python thread release, or depsgraph evaluation";

// Shared local stand-ins for the RNA builder surface. Each converted file
// carries its own copy; module wiring and deduplication are a later phase.

/// One entry of an RNA enum property item table. Headings and separators
/// keep `kind` set accordingly and carry no identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EnumItem {
    pub value: i32,
    pub identifier: &'static str,
    /// Icon constant name as written upstream (`"0"` when none).
    pub icon: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    /// `"item"`, `"heading"` or `"separator"`.
    pub kind: &'static str,
}

/// An RNA struct definition (`add_struct` plus its chained calls).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StructDef {
    pub name: &'static str,
    pub base: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    pub sdna: &'static str,
    pub icon: &'static str,
    pub path_func: &'static str,
    /// Remaining chained builder calls, verbatim, `; `-separated.
    pub flags: &'static str,
}

/// An RNA property definition, or a function parameter when nested in a
/// [`FunctionDef`]. Empty strings mean the builder call was not made;
/// ranges/defaults keep the exact upstream expression text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PropDef {
    pub struct_name: &'static str,
    pub identifier: &'static str,
    /// Builder kind: bool/int/float/enum/string/pointer/collection/array.
    pub kind: &'static str,
    /// `PROP_*` subtype, empty when none was given.
    pub subtype: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    /// DNA binding, e.g. `sdna:flag,PROF_USE_CLIP` or `sdna_negative:...`.
    pub sdna: &'static str,
    pub range: &'static str,
    pub soft_range: &'static str,
    pub default_value: &'static str,
    pub step: &'static str,
    pub precision: &'static str,
    /// Name of the enum item table in [`ENUM_TABLES`], when static.
    pub enum_items: &'static str,
    /// Getter/setter/item-function callback names, verbatim.
    pub funcs: &'static str,
    /// Update callback / notifier expression, verbatim.
    pub update: &'static str,
    pub editable: &'static str,
    pub struct_type: &'static str,
    /// Remaining chained builder calls, verbatim, `; `-separated.
    pub flags: &'static str,
    /// Extra positional builder arguments (array size, subtype, ...).
    pub args: &'static str,
}

/// An RNA function definition (`add_function`) with its parameters.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FunctionDef {
    pub struct_name: &'static str,
    pub identifier: &'static str,
    pub callback: &'static str,
    pub description: &'static str,
    pub flags: &'static str,
    pub params: &'static [PropDef],
}

/// Look up a property definition by owning struct and identifier.
pub fn find_property(struct_name: &str, identifier: &str) -> Option<&'static PropDef> {
    PROPERTIES
        .iter()
        .find(|p| p.struct_name == struct_name && p.identifier == identifier)
}

/// Look up a struct definition by name.
pub fn find_struct(name: &str) -> Option<&'static StructDef> {
    STRUCTS.iter().find(|s| s.name == name)
}

/// Look up a static enum item table by its upstream variable name.
pub fn enum_table(name: &str) -> Option<&'static [EnumItem]> {
    ENUM_TABLES.iter().find(|(n, _)| *n == name).map(|(_, items)| *items)
}

/// Identifier for an enum value, skipping headings/separators.
pub fn enum_identifier(table: &str, value: i32) -> Option<&'static str> {
    enum_table(table)?
        .iter()
        .find(|i| i.kind == "item" && i.value == value)
        .map(|i| i.identifier)
}

/// Value for an enum identifier, skipping headings/separators.
pub fn enum_value(table: &str, identifier: &str) -> Option<i32> {
    enum_table(table)?
        .iter()
        .find(|i| i.kind == "item" && i.identifier == identifier)
        .map(|i| i.value)
}


/// Context mode values (`eContextObjectMode`, verified in BKE_context.hh).
/// Note the enum order differs from the RNA item order: edit-curves is 7.
pub mod mode {
    pub const EDIT_MESH: i32 = 0;
    pub const EDIT_CURVE: i32 = 1;
    pub const EDIT_SURFACE: i32 = 2;
    pub const EDIT_TEXT: i32 = 3;
    pub const EDIT_ARMATURE: i32 = 4;
    pub const EDIT_METABALL: i32 = 5;
    pub const EDIT_LATTICE: i32 = 6;
    pub const EDIT_CURVES: i32 = 7;
    pub const EDIT_GREASE_PENCIL: i32 = 8;
    pub const EDIT_POINTCLOUD: i32 = 9;
    pub const POSE: i32 = 10;
    pub const SCULPT: i32 = 11;
    pub const PAINT_WEIGHT: i32 = 12;
    pub const PAINT_VERTEX: i32 = 13;
    pub const PAINT_TEXTURE: i32 = 14;
    pub const PARTICLE: i32 = 15;
    pub const OBJECT: i32 = 16;
    pub const PAINT_GPENCIL_LEGACY: i32 = 17;
    pub const EDIT_GPENCIL_LEGACY: i32 = 18;
    pub const SCULPT_GPENCIL_LEGACY: i32 = 19;
    pub const WEIGHT_GPENCIL_LEGACY: i32 = 20;
    pub const VERTEX_GPENCIL_LEGACY: i32 = 21;
    pub const SCULPT_CURVES: i32 = 22;
    pub const PAINT_GREASE_PENCIL: i32 = 23;
    pub const SCULPT_GREASE_PENCIL: i32 = 24;
    pub const WEIGHT_GREASE_PENCIL: i32 = 25;
    pub const VERTEX_GREASE_PENCIL: i32 = 26;
}

/// A resolved RNA pointer: owning id name, struct type, and slot name.
/// `None` from a getter models the null pointer upstream returns when
/// the slot is empty (background mode, cursor outside a window, ...).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContextPointer {
    pub owner: Option<String>,
    pub struct_type: &'static str,
    pub data: String,
}

fn ptr(owner: Option<&str>, struct_type: &'static str, data: &Option<String>) -> Option<ContextPointer> {
    data.as_ref().map(|d| ContextPointer {
        owner: owner.map(str::to_owned),
        struct_type,
        data: d.clone(),
    })
}

/// Local stand-in for `bContext` plus the scene pieces the getters read.
#[derive(Debug, Default, Clone)]
pub struct Context {
    pub window_manager: Option<String>,
    pub window: Option<String>,
    pub workspace: Option<String>,
    pub screen: Option<String>,
    pub area: Option<String>,
    pub space_data: Option<String>,
    pub region: Option<String>,
    pub region_popup: Option<String>,
    /// Region data only exists for the 3D view space upstream.
    pub has_view3d: bool,
    pub region_data: Option<String>,
    pub gizmo_group: Option<String>,
    pub asset: Option<String>,
    pub main: Option<String>,
    pub scene: Option<String>,
    pub view_layer: Option<String>,
    /// Render engine idname, e.g. the value copied by the string getter.
    pub engine: String,
    pub collection: Option<String>,
    pub layer_collection: Option<String>,
    pub tool_settings: Option<String>,
    /// Sequencer space: tool settings come from the sequencer scene.
    pub in_sequencer_space: bool,
    pub sequencer_scene: Option<String>,
    pub sequencer_tool_settings: Option<String>,
    pub preferences: String,
    pub mode: i32,
    /// Set once the evaluated depsgraph has been ensured.
    pub evaluated_depsgraph_ready: bool,
}

impl Context {
    pub fn window_manager(&self) -> Option<ContextPointer> {
        ptr(None, "WindowManager", &self.window_manager)
    }
    pub fn window(&self) -> Option<ContextPointer> {
        ptr(self.window_manager.as_deref(), "Window", &self.window)
    }
    pub fn workspace(&self) -> Option<ContextPointer> {
        ptr(None, "WorkSpace", &self.workspace)
    }
    pub fn screen(&self) -> Option<ContextPointer> {
        ptr(None, "Screen", &self.screen)
    }
    pub fn area(&self) -> Option<ContextPointer> {
        ptr(self.screen.as_deref(), "Area", &self.area)
    }
    pub fn space_data(&self) -> Option<ContextPointer> {
        ptr(self.screen.as_deref(), "Space", &self.space_data)
    }
    pub fn region(&self) -> Option<ContextPointer> {
        ptr(self.screen.as_deref(), "Region", &self.region)
    }
    pub fn region_popup(&self) -> Option<ContextPointer> {
        ptr(self.screen.as_deref(), "Region", &self.region_popup)
    }
    /// Null unless the current space is a 3D view.
    pub fn region_data(&self) -> Option<ContextPointer> {
        if !self.has_view3d {
            return None;
        }
        ptr(self.screen.as_deref(), "RegionView3D", &self.region_data)
    }
    pub fn gizmo_group(&self) -> Option<ContextPointer> {
        ptr(None, "GizmoGroup", &self.gizmo_group)
    }
    pub fn asset(&self) -> Option<ContextPointer> {
        ptr(None, "AssetRepresentation", &self.asset)
    }
    pub fn blend_data(&self) -> Option<ContextPointer> {
        ptr(None, "BlendData", &self.main)
    }
    pub fn scene(&self) -> Option<ContextPointer> {
        ptr(None, "Scene", &self.scene)
    }
    pub fn view_layer(&self) -> Option<ContextPointer> {
        ptr(self.scene.as_deref(), "ViewLayer", &self.view_layer)
    }
    pub fn engine(&self) -> &str {
        &self.engine
    }
    /// String length callback paired with the engine getter.
    pub fn engine_length(&self) -> usize {
        self.engine.len()
    }
    pub fn collection(&self) -> Option<ContextPointer> {
        ptr(None, "Collection", &self.collection)
    }
    pub fn layer_collection(&self) -> Option<ContextPointer> {
        ptr(self.scene.as_deref(), "LayerCollection", &self.layer_collection)
    }
    /// In the sequencer space the sequencer scene's tool settings win,
    /// when that scene exists; otherwise the active scene's are used.
    pub fn tool_settings(&self) -> Option<ContextPointer> {
        if self.in_sequencer_space {
            if let Some(scene) = &self.sequencer_scene {
                return ptr(Some(scene), "ToolSettings", &self.sequencer_tool_settings);
            }
        }
        ptr(self.scene.as_deref(), "ToolSettings", &self.tool_settings)
    }
    pub fn preferences(&self) -> ContextPointer {
        ContextPointer { owner: None, struct_type: "Preferences", data: self.preferences.clone() }
    }
    pub fn mode(&self) -> i32 {
        self.mode
    }
    pub fn mode_identifier(&self) -> Option<&'static str> {
        enum_identifier("rna_enum_context_mode_items", self.mode)
    }
    /// Ensures (once) and returns the evaluated depsgraph handle.
    /// Upstream this re-evaluates edited data-blocks and invalidates
    /// previously handed-out evaluated references.
    pub fn evaluated_depsgraph_get(&mut self) -> ContextPointer {
        self.evaluated_depsgraph_ready = true;
        ContextPointer {
            owner: self.scene.clone(),
            struct_type: "Depsgraph",
            data: "evaluated".to_owned(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Context {
        Context {
            window_manager: Some("WM".into()),
            window: Some("Win".into()),
            screen: Some("Layout".into()),
            area: Some("VIEW_3D".into()),
            scene: Some("Scene".into()),
            view_layer: Some("ViewLayer".into()),
            engine: "BLENDER_EEVEE".into(),
            tool_settings: Some("ToolSettings".into()),
            mode: mode::EDIT_CURVES,
            ..Default::default()
        }
    }

    #[test]
    fn getters_resolve_owners() {
        let c = sample();
        assert_eq!(c.window().unwrap().owner.as_deref(), Some("WM"));
        assert_eq!(c.area().unwrap().struct_type, "Area");
        assert_eq!(c.view_layer().unwrap().owner.as_deref(), Some("Scene"));
        assert_eq!(c.engine_length(), "BLENDER_EEVEE".len());
        assert!(c.region().is_none());
        assert_eq!(c.mode_identifier(), Some("EDIT_CURVES"));
        assert_eq!(enum_value("rna_enum_context_mode_items", "POSE"), Some(10));
    }

    #[test]
    fn region_data_needs_view3d() {
        let mut c = sample();
        c.region_data = Some("RegionView3D".into());
        assert!(c.region_data().is_none());
        c.has_view3d = true;
        assert!(c.region_data().is_some());
    }

    #[test]
    fn sequencer_tool_settings_win() {
        let mut c = sample();
        c.in_sequencer_space = true;
        // No sequencer scene yet: falls back to the active scene.
        assert_eq!(c.tool_settings().unwrap().owner.as_deref(), Some("Scene"));
        c.sequencer_scene = Some("SeqScene".into());
        c.sequencer_tool_settings = Some("SeqToolSettings".into());
        let ts = c.tool_settings().unwrap();
        assert_eq!(ts.owner.as_deref(), Some("SeqScene"));
        assert_eq!(ts.data, "SeqToolSettings");
    }

    #[test]
    fn definition_table_shape() {
        assert_eq!(STRUCTS.len(), 1);
        assert_eq!(PROPERTIES.len(), 20);
        assert!(PROPERTIES.iter().all(|p| p.editable == "false"));
        let space = find_property("Context", "space_data").unwrap();
        assert_eq!(space.struct_type, "Space");
        assert_eq!(FUNCTIONS[0].identifier, "evaluated_depsgraph_get");
    }
}

// Definition tables extracted from the original builder calls in this file.
pub const STRUCTS: &[StructDef] = &[
    StructDef { name: "Context", base: "", label: "Context", description: "Current windowmanager and data context", sdna: "sdna:bContext", icon: "", path_func: "", flags: "" },
];
pub const PROPERTIES: &[PropDef] = &[
    PropDef { struct_name: "Context", identifier: "window_manager", kind: "pointer", subtype: "", label: "", description: "", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "\"rna_Context_manager_get\"", update: "", editable: "false", struct_type: "WindowManager", flags: "", args: "" },
    PropDef { struct_name: "Context", identifier: "window", kind: "pointer", subtype: "", label: "", description: "", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "\"rna_Context_window_get\"", update: "", editable: "false", struct_type: "Window", flags: "", args: "" },
    PropDef { struct_name: "Context", identifier: "workspace", kind: "pointer", subtype: "", label: "", description: "", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "\"rna_Context_workspace_get\"", update: "", editable: "false", struct_type: "WorkSpace", flags: "", args: "" },
    PropDef { struct_name: "Context", identifier: "screen", kind: "pointer", subtype: "", label: "", description: "", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "\"rna_Context_screen_get\"", update: "", editable: "false", struct_type: "Screen", flags: "", args: "" },
    PropDef { struct_name: "Context", identifier: "area", kind: "pointer", subtype: "", label: "", description: "", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "\"rna_Context_area_get\"", update: "", editable: "false", struct_type: "Area", flags: "", args: "" },
    PropDef { struct_name: "Context", identifier: "space_data", kind: "pointer", subtype: "", label: "", description: "The current space, may be None in background-mode, when the cursor is outside the window or when using menu-search", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "\"rna_Context_space_data_get\"", update: "", editable: "false", struct_type: "Space", flags: "", args: "" },
    PropDef { struct_name: "Context", identifier: "region", kind: "pointer", subtype: "", label: "", description: "", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "\"rna_Context_region_get\"", update: "", editable: "false", struct_type: "Region", flags: "", args: "" },
    PropDef { struct_name: "Context", identifier: "region_popup", kind: "pointer", subtype: "", label: "Popup Region", description: "The temporary region for pop-ups (including menus and pop-overs)", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "\"rna_Context_region_popup_get\"", update: "", editable: "false", struct_type: "Region", flags: "", args: "" },
    PropDef { struct_name: "Context", identifier: "region_data", kind: "pointer", subtype: "", label: "", description: "", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "\"rna_Context_region_data_get\"", update: "", editable: "false", struct_type: "RegionView3D", flags: "", args: "" },
    PropDef { struct_name: "Context", identifier: "gizmo_group", kind: "pointer", subtype: "", label: "", description: "", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "\"rna_Context_gizmo_group_get\"", update: "", editable: "false", struct_type: "GizmoGroup", flags: "", args: "" },
    PropDef { struct_name: "Context", identifier: "asset", kind: "pointer", subtype: "", label: "", description: "", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "\"rna_Context_asset_get\"", update: "", editable: "false", struct_type: "AssetRepresentation", flags: "", args: "" },
    PropDef { struct_name: "Context", identifier: "blend_data", kind: "pointer", subtype: "", label: "", description: "", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "\"rna_Context_main_get\"", update: "", editable: "false", struct_type: "BlendData", flags: "", args: "" },
    PropDef { struct_name: "Context", identifier: "scene", kind: "pointer", subtype: "", label: "", description: "", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "\"rna_Context_scene_get\"", update: "", editable: "false", struct_type: "Scene", flags: "", args: "" },
    PropDef { struct_name: "Context", identifier: "view_layer", kind: "pointer", subtype: "", label: "", description: "", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "\"rna_Context_view_layer_get\"", update: "", editable: "false", struct_type: "ViewLayer", flags: "", args: "" },
    PropDef { struct_name: "Context", identifier: "engine", kind: "string", subtype: "", label: "", description: "", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "\"rna_Context_engine_get\", \"rna_Context_engine_length\"", update: "", editable: "false", struct_type: "", flags: "", args: "" },
    PropDef { struct_name: "Context", identifier: "collection", kind: "pointer", subtype: "", label: "", description: "", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "\"rna_Context_collection_get\"", update: "", editable: "false", struct_type: "Collection", flags: "", args: "" },
    PropDef { struct_name: "Context", identifier: "layer_collection", kind: "pointer", subtype: "", label: "", description: "", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "\"rna_Context_layer_collection_get\"", update: "", editable: "false", struct_type: "LayerCollection", flags: "", args: "" },
    PropDef { struct_name: "Context", identifier: "tool_settings", kind: "pointer", subtype: "", label: "", description: "", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "\"rna_Context_tool_settings_get\"", update: "", editable: "false", struct_type: "ToolSettings", flags: "", args: "" },
    PropDef { struct_name: "Context", identifier: "preferences", kind: "pointer", subtype: "", label: "", description: "", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "\"rna_Context_preferences_get\"", update: "", editable: "false", struct_type: "Preferences", flags: "", args: "" },
    PropDef { struct_name: "Context", identifier: "mode", kind: "enum", subtype: "", label: "", description: "", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "rna_enum_context_mode_items", funcs: "\"rna_Context_mode_get\"", update: "", editable: "false", struct_type: "", flags: "", args: "" },
];
pub const FUNCTIONS: &[FunctionDef] = &[
    FunctionDef { struct_name: "Context", identifier: "evaluated_depsgraph_get", callback: "rna_Context_evaluated_depsgraph_get", description: "Get the dependency graph for the current scene and view layer, to access to data-blocks with animation and modifiers applied. If any data-blocks have been edited, the dependency graph will be updated. This invalidates all references to evaluated data-blocks from the dependency graph.", flags: "", params: &[
        PropDef { struct_name: "Context", identifier: "depsgraph", kind: "pointer", subtype: "", label: "", description: "Evaluated dependency graph", sdna: "", range: "", soft_range: "", default_value: "", step: "", precision: "", enum_items: "", funcs: "", update: "", editable: "", struct_type: "Depsgraph", flags: "never_null; function_return", args: "" },
    ] },
];
pub const ENUM_TABLES: &[(&str, &[EnumItem])] = &[
    ("rna_enum_context_mode_items", &[
        EnumItem { value: 0, identifier: "EDIT_MESH", icon: "0", name: "Mesh Edit", description: "", kind: "item" },
        EnumItem { value: 1, identifier: "EDIT_CURVE", icon: "0", name: "Curve Edit", description: "", kind: "item" },
        EnumItem { value: 7, identifier: "EDIT_CURVES", icon: "0", name: "Curves Edit", description: "", kind: "item" },
        EnumItem { value: 2, identifier: "EDIT_SURFACE", icon: "0", name: "Surface Edit", description: "", kind: "item" },
        EnumItem { value: 3, identifier: "EDIT_TEXT", icon: "0", name: "Text Edit", description: "", kind: "item" },
        EnumItem { value: 4, identifier: "EDIT_ARMATURE", icon: "0", name: "Armature Edit", description: "", kind: "item" },
        EnumItem { value: 5, identifier: "EDIT_METABALL", icon: "0", name: "Metaball Edit", description: "", kind: "item" },
        EnumItem { value: 6, identifier: "EDIT_LATTICE", icon: "0", name: "Lattice Edit", description: "", kind: "item" },
        EnumItem { value: 8, identifier: "EDIT_GREASE_PENCIL", icon: "0", name: "Grease Pencil Edit", description: "", kind: "item" },
        EnumItem { value: 9, identifier: "EDIT_POINTCLOUD", icon: "0", name: "Point Cloud Edit", description: "", kind: "item" },
        EnumItem { value: 10, identifier: "POSE", icon: "0", name: "Pose", description: "", kind: "item" },
        EnumItem { value: 11, identifier: "SCULPT", icon: "0", name: "Sculpt", description: "", kind: "item" },
        EnumItem { value: 12, identifier: "PAINT_WEIGHT", icon: "0", name: "Weight Paint", description: "", kind: "item" },
        EnumItem { value: 13, identifier: "PAINT_VERTEX", icon: "0", name: "Vertex Paint", description: "", kind: "item" },
        EnumItem { value: 14, identifier: "PAINT_TEXTURE", icon: "0", name: "Texture Paint", description: "", kind: "item" },
        EnumItem { value: 15, identifier: "PARTICLE", icon: "0", name: "Particle", description: "", kind: "item" },
        EnumItem { value: 16, identifier: "OBJECT", icon: "0", name: "Object", description: "", kind: "item" },
        EnumItem { value: 17, identifier: "PAINT_GPENCIL", icon: "0", name: "Grease Pencil Paint", description: "", kind: "item" },
        EnumItem { value: 18, identifier: "EDIT_GPENCIL", icon: "0", name: "Grease Pencil Edit", description: "", kind: "item" },
        EnumItem { value: 19, identifier: "SCULPT_GPENCIL", icon: "0", name: "Grease Pencil Sculpt", description: "", kind: "item" },
        EnumItem { value: 20, identifier: "WEIGHT_GPENCIL", icon: "0", name: "Grease Pencil Weight Paint", description: "", kind: "item" },
        EnumItem { value: 21, identifier: "VERTEX_GPENCIL", icon: "0", name: "Grease Pencil Vertex Paint", description: "", kind: "item" },
        EnumItem { value: 22, identifier: "SCULPT_CURVES", icon: "0", name: "Curves Sculpt", description: "", kind: "item" },
        EnumItem { value: 23, identifier: "PAINT_GREASE_PENCIL", icon: "0", name: "Grease Pencil Paint", description: "", kind: "item" },
        EnumItem { value: 24, identifier: "SCULPT_GREASE_PENCIL", icon: "0", name: "Grease Pencil Sculpt", description: "", kind: "item" },
        EnumItem { value: 25, identifier: "WEIGHT_GREASE_PENCIL", icon: "0", name: "Grease Pencil Weight Paint", description: "", kind: "item" },
        EnumItem { value: 26, identifier: "VERTEX_GREASE_PENCIL", icon: "0", name: "Grease Pencil Vertex Paint", description: "", kind: "item" },
    ]),
];

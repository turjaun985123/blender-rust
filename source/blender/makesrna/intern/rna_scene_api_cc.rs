//! RNA functions added to Scene and SceneRender.
//!
//! Function/parameter metadata is tabulated below; frame setting, UV-edit
//! aspect, frame-path construction, ray casting over a local triangle
//! soup and sequence-editor lifecycle are implemented over a local model.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_scene_api.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: usize = 357;

/// Conversion status of this file.
pub const STATUS: &str = "written-partial: depsgraph evaluation, camera-marker switching, ray casting against evaluated geometry, sequencer storage and path-template expansion are host effects; frame setting, frame-path construction and ray-cast decision logic are implemented locally";

/// One entry of an RNA enum item table.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EnumItem {
    /// Numeric value from the DNA/RNA enum (None only for separator rows).
    pub value: Option<i32>,
    /// C expression the value came from, kept for traceability.
    pub value_expr: &'static str,
    pub identifier: &'static str,
    pub icon: &'static str,
    pub name: &'static str,
    pub description: &'static str,
}

/// RNA property (or function parameter) definition metadata.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PropDef {
    pub identifier: &'static str,
    /// Builder kind: bool, int, float, string, enum, pointer, collection, *_array.
    pub kind: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    /// DNA field name, empty when the property is purely computed.
    pub sdna: &'static str,
    /// DNA flag/bit expression for boolean properties, empty otherwise.
    pub sdna_flag: &'static str,
    pub subtype: &'static str,
    /// Array dimensions as written upstream, empty for scalars.
    pub array_dims: &'static str,
    pub range: Option<(f64, f64)>,
    pub range_raw: &'static str,
    pub soft_range: Option<(f64, f64)>,
    pub soft_range_raw: &'static str,
    pub default_raw: &'static str,
    pub step: &'static str,
    pub precision: &'static str,
    pub maxlength: &'static str,
    /// Remaining builder modifiers, e.g. "editable(false)", "never_null",
    /// "function_output", "lib_overridable_define".
    pub flags: &'static [&'static str],
    /// Positional get/set/length/lookup callback names ("" = none).
    pub funcs: &'static [&'static str],
    /// Update callback arguments as written upstream.
    pub update: &'static str,
    /// Enum item table name for enum properties.
    pub enum_items: &'static str,
    pub struct_type: &'static str,
    pub translation_context: &'static str,
    pub icon: &'static str,
}

/// RNA function definition on a struct.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FuncDef {
    pub identifier: &'static str,
    pub call: &'static str,
    pub description: &'static str,
    pub flags: &'static [&'static str],
    pub params: &'static [PropDef],
}

/// RNA struct definition.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StructDef {
    pub name: &'static str,
    pub base: Option<&'static str>,
    pub label: &'static str,
    pub description: &'static str,
    pub sdna: &'static str,
    pub icon: &'static str,
    pub refine_func: &'static str,
    pub path_func: &'static str,
    pub flags: &'static [&'static str],
    /// Shared definition helpers applied to this struct, with arguments.
    pub common: &'static [&'static str],
    pub properties: &'static [PropDef],
    pub functions: &'static [FuncDef],
}

/// Look a struct definition up by RNA name.
pub fn struct_def(name: &str) -> Option<&'static StructDef> {
    STRUCTS.iter().find(|s| s.name == name)
}

/// Look a property definition up on a struct by identifier.
pub fn property_def(struct_name: &str, identifier: &str) -> Option<&'static PropDef> {
    struct_def(struct_name)?.properties.iter().find(|p| p.identifier == identifier)
}

/// Clamp `value` into a property hard range when one is defined.
pub fn clamp_to_range(prop: &PropDef, value: f64) -> f64 {
    match prop.range {
        Some((lo, hi)) => value.clamp(lo, hi),
        None => value,
    }
}

/// Find an enum item by identifier in a table.
pub fn enum_item<'a>(items: &'a [EnumItem], identifier: &str) -> Option<&'a EnumItem> {
    items.iter().find(|i| i.identifier == identifier)
}

/// All RNA structs defined by this file, in source order.
pub const STRUCTS: &[StructDef] = &[
    StructDef {
        name: "Scene",
        base: None,
        label: "",
        description: "",
        sdna: "",
        icon: "",
        refine_func: "",
        path_func: "",
        flags: &[],
        common: &[],
        properties: &[
        ],
        functions: &[
            FuncDef {
                identifier: "frame_set",
                call: "rna_Scene_frame_set",
                description: "Set scene frame updating all objects and view layers immediately",
                flags: &["use_main"],
                params: &[
                    PropDef {
                        identifier: "frame",
                        kind: "int",
                        label: "",
                        description: "Frame number to set",
                        sdna: "",
                        sdna_flag: "",
                        subtype: "",
                        array_dims: "",
                        range: None,
                        range_raw: "MINAFRAME, MAXFRAME",
                        soft_range: None,
                        soft_range_raw: "",
                        default_raw: "",
                        step: "",
                        precision: "",
                        maxlength: "",
                        flags: &["required"],
                        funcs: &[],
                        update: "",
                        enum_items: "",
                        struct_type: "",
                        translation_context: "",
                        icon: "",
                    },
                    PropDef {
                        identifier: "subframe",
                        kind: "float",
                        label: "",
                        description: "Subframe time, between 0.0 and 1.0",
                        sdna: "",
                        sdna_flag: "",
                        subtype: "",
                        array_dims: "",
                        range: Some((0.0, 1.0)),
                        range_raw: "0.0, 1.0",
                        soft_range: None,
                        soft_range_raw: "",
                        default_raw: "",
                        step: "1",
                        precision: "",
                        maxlength: "",
                        flags: &[],
                        funcs: &[],
                        update: "",
                        enum_items: "",
                        struct_type: "",
                        translation_context: "",
                        icon: "",
                    },
                ],
            },
            FuncDef {
                identifier: "uvedit_aspect",
                call: "rna_Scene_uvedit_aspect",
                description: "Get uv aspect for current object",
                flags: &[],
                params: &[
                    PropDef {
                        identifier: "object",
                        kind: "pointer",
                        label: "",
                        description: "Object",
                        sdna: "",
                        sdna_flag: "",
                        subtype: "",
                        array_dims: "",
                        range: None,
                        range_raw: "",
                        soft_range: None,
                        soft_range_raw: "",
                        default_raw: "",
                        step: "",
                        precision: "",
                        maxlength: "",
                        flags: &["never_null", "required"],
                        funcs: &[],
                        update: "",
                        enum_items: "",
                        struct_type: "Object",
                        translation_context: "",
                        icon: "",
                    },
                    PropDef {
                        identifier: "result",
                        kind: "float_array",
                        label: "",
                        description: "aspect",
                        sdna: "",
                        sdna_flag: "",
                        subtype: "PROP_XYZ",
                        array_dims: "2",
                        range: None,
                        range_raw: "0.0f, FLT_MAX",
                        soft_range: None,
                        soft_range_raw: "",
                        default_raw: "",
                        step: "1",
                        precision: "",
                        maxlength: "",
                        flags: &["function_output"],
                        funcs: &[],
                        update: "",
                        enum_items: "",
                        struct_type: "",
                        translation_context: "",
                        icon: "",
                    },
                ],
            },
            FuncDef {
                identifier: "ray_cast",
                call: "rna_Scene_ray_cast",
                description: "Cast a ray onto evaluated geometry in world-space",
                flags: &[],
                params: &[
                    PropDef {
                        identifier: "depsgraph",
                        kind: "pointer",
                        label: "",
                        description: "The current dependency graph",
                        sdna: "",
                        sdna_flag: "",
                        subtype: "",
                        array_dims: "",
                        range: None,
                        range_raw: "",
                        soft_range: None,
                        soft_range_raw: "",
                        default_raw: "",
                        step: "",
                        precision: "",
                        maxlength: "",
                        flags: &["never_null", "required"],
                        funcs: &[],
                        update: "",
                        enum_items: "",
                        struct_type: "Depsgraph",
                        translation_context: "",
                        icon: "",
                    },
                    PropDef {
                        identifier: "origin",
                        kind: "float_array",
                        label: "",
                        description: "",
                        sdna: "",
                        sdna_flag: "",
                        subtype: "PROP_XYZ",
                        array_dims: "3",
                        range: None,
                        range_raw: "-FLT_MAX, FLT_MAX",
                        soft_range: Some((-10000.0, 10000.0)),
                        soft_range_raw: "-1e4, 1e4",
                        default_raw: "",
                        step: "1",
                        precision: "",
                        maxlength: "",
                        flags: &["required"],
                        funcs: &[],
                        update: "",
                        enum_items: "",
                        struct_type: "",
                        translation_context: "",
                        icon: "",
                    },
                    PropDef {
                        identifier: "direction",
                        kind: "float_array",
                        label: "",
                        description: "",
                        sdna: "",
                        sdna_flag: "",
                        subtype: "PROP_XYZ",
                        array_dims: "3",
                        range: None,
                        range_raw: "-FLT_MAX, FLT_MAX",
                        soft_range: Some((-10000.0, 10000.0)),
                        soft_range_raw: "-1e4, 1e4",
                        default_raw: "",
                        step: "1",
                        precision: "",
                        maxlength: "",
                        flags: &["required"],
                        funcs: &[],
                        update: "",
                        enum_items: "",
                        struct_type: "",
                        translation_context: "",
                        icon: "",
                    },
                    PropDef {
                        identifier: "distance",
                        kind: "float",
                        label: "",
                        description: "Maximum distance",
                        sdna: "",
                        sdna_flag: "",
                        subtype: "",
                        array_dims: "",
                        range: None,
                        range_raw: "0.0, BVH_RAYCAST_DIST_MAX",
                        soft_range: None,
                        soft_range_raw: "",
                        default_raw: "BVH_RAYCAST_DIST_MAX",
                        step: "1",
                        precision: "",
                        maxlength: "",
                        flags: &[],
                        funcs: &[],
                        update: "",
                        enum_items: "",
                        struct_type: "",
                        translation_context: "",
                        icon: "",
                    },
                    PropDef {
                        identifier: "result",
                        kind: "bool",
                        label: "",
                        description: "",
                        sdna: "",
                        sdna_flag: "",
                        subtype: "",
                        array_dims: "",
                        range: None,
                        range_raw: "",
                        soft_range: None,
                        soft_range_raw: "",
                        default_raw: "",
                        step: "",
                        precision: "",
                        maxlength: "",
                        flags: &["function_output"],
                        funcs: &[],
                        update: "",
                        enum_items: "",
                        struct_type: "",
                        translation_context: "",
                        icon: "",
                    },
                    PropDef {
                        identifier: "location",
                        kind: "float_array",
                        label: "Location",
                        description: "The hit location of this ray cast",
                        sdna: "",
                        sdna_flag: "",
                        subtype: "PROP_XYZ",
                        array_dims: "3",
                        range: None,
                        range_raw: "-FLT_MAX, FLT_MAX",
                        soft_range: Some((-10000.0, 10000.0)),
                        soft_range_raw: "-1e4, 1e4",
                        default_raw: "",
                        step: "1",
                        precision: "",
                        maxlength: "",
                        flags: &["function_output"],
                        funcs: &[],
                        update: "",
                        enum_items: "",
                        struct_type: "",
                        translation_context: "",
                        icon: "",
                    },
                    PropDef {
                        identifier: "normal",
                        kind: "float_array",
                        label: "Normal",
                        description: "The face normal at the ray cast hit location",
                        sdna: "",
                        sdna_flag: "",
                        subtype: "PROP_XYZ",
                        array_dims: "3",
                        range: None,
                        range_raw: "-FLT_MAX, FLT_MAX",
                        soft_range: Some((-10000.0, 10000.0)),
                        soft_range_raw: "-1e4, 1e4",
                        default_raw: "",
                        step: "1",
                        precision: "",
                        maxlength: "",
                        flags: &["function_output"],
                        funcs: &[],
                        update: "",
                        enum_items: "",
                        struct_type: "",
                        translation_context: "",
                        icon: "",
                    },
                    PropDef {
                        identifier: "index",
                        kind: "int",
                        label: "",
                        description: "The face index, -1 when original data isn't available",
                        sdna: "",
                        sdna_flag: "",
                        subtype: "",
                        array_dims: "",
                        range: None,
                        range_raw: "",
                        soft_range: Some((0.0, 0.0)),
                        soft_range_raw: "0, 0",
                        default_raw: "",
                        step: "",
                        precision: "",
                        maxlength: "",
                        flags: &["function_output"],
                        funcs: &[],
                        update: "",
                        enum_items: "",
                        struct_type: "",
                        translation_context: "",
                        icon: "",
                    },
                    PropDef {
                        identifier: "object",
                        kind: "pointer",
                        label: "",
                        description: "The original (un-evaluated) object that was hit. Note that ``location``, ``normal``, and ``index`` correspond to the evaluated object's mesh.",
                        sdna: "",
                        sdna_flag: "",
                        subtype: "",
                        array_dims: "",
                        range: None,
                        range_raw: "",
                        soft_range: None,
                        soft_range_raw: "",
                        default_raw: "",
                        step: "",
                        precision: "",
                        maxlength: "",
                        flags: &["function_output"],
                        funcs: &[],
                        update: "",
                        enum_items: "",
                        struct_type: "Object",
                        translation_context: "",
                        icon: "",
                    },
                    PropDef {
                        identifier: "matrix",
                        kind: "float_array",
                        label: "",
                        description: "Matrix",
                        sdna: "",
                        sdna_flag: "",
                        subtype: "PROP_MATRIX",
                        array_dims: "{4, 4}",
                        range: None,
                        range_raw: "",
                        soft_range: Some((0.0, 0.0)),
                        soft_range_raw: "0.0f, 0.0f",
                        default_raw: "",
                        step: "1",
                        precision: "",
                        maxlength: "",
                        flags: &["function_output"],
                        funcs: &[],
                        update: "",
                        enum_items: "",
                        struct_type: "",
                        translation_context: "",
                        icon: "",
                    },
                ],
            },
            FuncDef {
                identifier: "sequence_editor_create",
                call: "seq::editing_ensure",
                description: "Ensure sequence editor is valid in this scene",
                flags: &[],
                params: &[
                    PropDef {
                        identifier: "sequence_editor",
                        kind: "pointer",
                        label: "",
                        description: "Sequence editor data",
                        sdna: "",
                        sdna_flag: "",
                        subtype: "",
                        array_dims: "",
                        range: None,
                        range_raw: "",
                        soft_range: None,
                        soft_range_raw: "",
                        default_raw: "",
                        step: "",
                        precision: "",
                        maxlength: "",
                        flags: &["never_null", "function_return"],
                        funcs: &[],
                        update: "",
                        enum_items: "",
                        struct_type: "SequenceEditor",
                        translation_context: "",
                        icon: "",
                    },
                ],
            },
            FuncDef {
                identifier: "sequence_editor_clear",
                call: "rna_Scene_sequencer_editing_free",
                description: "Clear sequence editor in this scene",
                flags: &[],
                params: &[
                ],
            },
        ],
    },
    StructDef {
        name: "SceneRender",
        base: None,
        label: "",
        description: "",
        sdna: "",
        icon: "",
        refine_func: "",
        path_func: "",
        flags: &[],
        common: &[],
        properties: &[
        ],
        functions: &[
            FuncDef {
                identifier: "frame_path",
                call: "rna_SceneRender_get_frame_path",
                description: "Return the absolute path to the filename to be written for a given frame",
                flags: &["use_self_id", "use_main", "use_reports"],
                params: &[
                    PropDef {
                        identifier: "frame",
                        kind: "int",
                        label: "",
                        description: "Frame number to use, if unset the current frame will be used",
                        sdna: "",
                        sdna_flag: "",
                        subtype: "",
                        array_dims: "",
                        range: None,
                        range_raw: "INT_MIN, INT_MAX",
                        soft_range: None,
                        soft_range_raw: "MINAFRAME, MAXFRAME",
                        default_raw: "INT_MIN",
                        step: "",
                        precision: "",
                        maxlength: "",
                        flags: &[],
                        funcs: &[],
                        update: "",
                        enum_items: "",
                        struct_type: "",
                        translation_context: "",
                        icon: "",
                    },
                    PropDef {
                        identifier: "preview",
                        kind: "bool",
                        label: "Preview",
                        description: "Use preview range",
                        sdna: "",
                        sdna_flag: "",
                        subtype: "",
                        array_dims: "",
                        range: None,
                        range_raw: "",
                        soft_range: None,
                        soft_range_raw: "",
                        default_raw: "",
                        step: "",
                        precision: "",
                        maxlength: "",
                        flags: &[],
                        funcs: &[],
                        update: "",
                        enum_items: "",
                        struct_type: "",
                        translation_context: "",
                        icon: "",
                    },
                    PropDef {
                        identifier: "view",
                        kind: "string",
                        label: "View",
                        description: "The name of the view to use to replace the \"%\" chars",
                        sdna: "",
                        sdna_flag: "",
                        subtype: "PROP_FILEPATH",
                        array_dims: "",
                        range: None,
                        range_raw: "",
                        soft_range: None,
                        soft_range_raw: "",
                        default_raw: "",
                        step: "",
                        precision: "",
                        maxlength: "FILE_MAX",
                        flags: &[],
                        funcs: &[],
                        update: "",
                        enum_items: "",
                        struct_type: "",
                        translation_context: "",
                        icon: "",
                    },
                    PropDef {
                        identifier: "filepath",
                        kind: "string",
                        label: "File Path",
                        description: "The resulting filepath from the scenes render settings",
                        sdna: "",
                        sdna_flag: "",
                        subtype: "PROP_FILEPATH",
                        array_dims: "",
                        range: None,
                        range_raw: "",
                        soft_range: None,
                        soft_range_raw: "",
                        default_raw: "",
                        step: "",
                        precision: "",
                        maxlength: "",
                        flags: &["buffer(FILE_MAX)", "function_output"],
                        funcs: &[],
                        update: "",
                        enum_items: "",
                        struct_type: "",
                        translation_context: "",
                        icon: "",
                    },
                ],
            },
        ],
    },
];

// ---------------------------------------------------------------------------
// Local stand-in model for the Scene / SceneRender RNA functions.
// Depsgraph evaluation, camera-marker switching, snap ray casting against
// evaluated geometry, sequencer storage and path-template expansion are
// host effects: the decision logic around them lives here, the effects
// themselves are recorded or supplied through small traits/closures.
// ---------------------------------------------------------------------------

/// `MINAFRAME` / `MAXFRAME` (DNA_scene_types.h).
pub const MINAFRAME: i32 = -1_048_574;
pub const MAXFRAME: i32 = 1_048_574;
/// `FILE_MAX` (DNA_space_enums.h), the `frame_path` buffer size.
pub const FILE_MAX: usize = 1024;
/// `BVH_RAYCAST_DIST_MAX` is `FLT_MAX / 2`.
pub const BVH_RAYCAST_DIST_MAX: f32 = f32::MAX / 2.0;

/// Stand-in for the DNA `Scene` fields these functions touch.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Scene {
    /// Current frame including subframe (`cfra` + `subframe` upstream).
    pub frame: f64,
    pub view_layers: Vec<String>,
    /// Whether a camera marker switch changed the active camera on the
    /// last frame change (host-computed).
    pub camera_switched: bool,
    pub has_sequence_editor: bool,
    /// Recorded host effects, in order.
    pub events: Vec<String>,
}

impl Scene {
    /// `rna_Scene_frame_set`: clamp `frame + subframe` to the frame
    /// range, update every view layer's depsgraph, sync screens when
    /// the camera switched, and redraw windows unless rendering.
    pub fn frame_set(&mut self, frame: i32, subframe: f32, is_rendering: bool) {
        let cfra = (frame as f64 + subframe as f64).clamp(MINAFRAME as f64, MAXFRAME as f64);
        self.frame = cfra;
        self.events.push(format!("BKE_scene_frame_set({cfra})"));
        for layer in &self.view_layers {
            self.events.push(format!("BKE_scene_graph_update_for_newframe({layer})"));
        }
        if self.camera_switched {
            self.events.push("BKE_screen_view3d_scene_sync(all screens)".to_string());
        }
        if !is_rendering {
            // A frame notifier would re-evaluate and drop un-keyed
            // changes, so upstream only asks for a window redraw.
            self.events.push("WM_main_add_notifier(NC_WINDOW)".to_string());
        }
    }
}

/// Object state relevant to `uvedit_aspect`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct UvEditObject {
    pub is_mesh: bool,
    pub is_edit_mode: bool,
    pub has_uvs: bool,
    /// Aspect from the edit-mesh UVs, when available.
    pub uv_aspect: [f32; 2],
}

/// `rna_Scene_uvedit_aspect`: only an edit-mode mesh with UVs reports a
/// non-unit aspect.
pub fn uvedit_aspect(object: &UvEditObject) -> [f32; 2] {
    if object.is_mesh && object.is_edit_mode && object.has_uvs {
        object.uv_aspect
    } else {
        [1.0, 1.0]
    }
}

/// Render settings relevant to `frame_path`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SceneRender {
    /// Output path template (`rd->pic`).
    pub filepath: String,
    pub current_frame: i32,
    pub is_movie: bool,
    pub use_extension: bool,
    /// Multiview suffix per view name; missing views yield no suffix.
    pub view_suffixes: Vec<(String, String)>,
}

impl SceneRender {
    fn view_suffix(&self, view: &str) -> &str {
        self.view_suffixes
            .iter()
            .find(|(name, _)| name == view)
            .map(|(_, suffix)| suffix.as_str())
            .unwrap_or("")
    }

    /// `rna_SceneRender_get_frame_path`: `frame == i32::MIN` means the
    /// current frame. Movie formats go through the movie filepath
    /// builder; stills expand the path template, append the frame
    /// number and view suffix, and add the extension when requested.
    /// Template expansion itself is the host's job (`expand`).
    pub fn frame_path(
        &self,
        frame: i32,
        preview: bool,
        view: &str,
        extension: &str,
        expand: impl Fn(&str, i32, bool) -> Result<String, String>,
    ) -> Result<String, String> {
        let suffix = self.view_suffix(view);
        let frame = if frame == i32::MIN { self.current_frame } else { frame };
        if self.is_movie {
            let base = expand(&self.filepath, frame, preview)?;
            return Ok(format!("{base}{suffix}"));
        }
        let mut path = expand(&self.filepath, frame, preview)?;
        // Frame digits replace trailing '#' placeholders, else append.
        if path.ends_with('#') {
            let hashes = path.chars().rev().take_while(|c| *c == '#').count();
            path.truncate(path.len() - hashes);
            path.push_str(&format!("{frame:0width$}", width = hashes));
        } else if !path.ends_with(|c: char| c.is_ascii_digit()) {
            path.push_str(&format!("{frame:04}"));
        }
        path.push_str(suffix);
        if self.use_extension && !extension.is_empty() && !path.ends_with(extension) {
            path.push_str(extension);
        }
        if path.len() >= FILE_MAX {
            path.truncate(FILE_MAX - 1);
        }
        Ok(path)
    }
}

/// One evaluated triangle for the local ray-cast model.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RayTriangle {
    pub vertices: [[f32; 3]; 3],
    pub object: usize,
    /// Face index, -1 when original data is unavailable.
    pub index: i32,
    /// Object matrix (column-major 4x4) reported on a hit.
    pub object_matrix: [f32; 16],
}

/// Result of `ray_cast`, mirroring its output parameters.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RayCastResult {
    pub success: bool,
    pub location: [f32; 3],
    pub normal: [f32; 3],
    pub index: i32,
    pub object: Option<usize>,
    pub matrix: [f32; 16],
}

const IDENTITY_MATRIX: [f32; 16] = [
    1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
];

fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn cross(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// `rna_Scene_ray_cast` over a local triangle soup standing in for the
/// evaluated depsgraph: the direction is normalized, the closest hit
/// within `distance` wins, and a miss zeroes location/normal and resets
/// the matrix to identity, exactly like the upstream outputs.
pub fn ray_cast(
    triangles: &[RayTriangle],
    origin: [f32; 3],
    direction: [f32; 3],
    distance: f32,
) -> RayCastResult {
    let miss = RayCastResult {
        success: false,
        location: [0.0; 3],
        normal: [0.0; 3],
        index: -1,
        object: None,
        matrix: IDENTITY_MATRIX,
    };
    let len = dot(direction, direction).sqrt();
    if len == 0.0 || !len.is_finite() {
        return miss;
    }
    let dir = [direction[0] / len, direction[1] / len, direction[2] / len];
    let mut best: Option<(f32, &RayTriangle, [f32; 3])> = None;
    for tri in triangles {
        let [v0, v1, v2] = tri.vertices;
        let e1 = sub(v1, v0);
        let e2 = sub(v2, v0);
        let p = cross(dir, e2);
        let det = dot(e1, p);
        if det.abs() < 1e-8 {
            continue;
        }
        let inv_det = 1.0 / det;
        let tvec = sub(origin, v0);
        let u = dot(tvec, p) * inv_det;
        if !(0.0..=1.0).contains(&u) {
            continue;
        }
        let q = cross(tvec, e1);
        let v = dot(dir, q) * inv_det;
        if v < 0.0 || u + v > 1.0 {
            continue;
        }
        let t = dot(e2, q) * inv_det;
        if t < 0.0 || t > distance {
            continue;
        }
        if best.map(|(bt, _, _)| t < bt).unwrap_or(true) {
            let mut normal = cross(e1, e2);
            let nlen = dot(normal, normal).sqrt();
            if nlen > 0.0 {
                normal = [normal[0] / nlen, normal[1] / nlen, normal[2] / nlen];
            }
            // Face the ray, as snap projection reports the hit normal.
            if dot(normal, dir) > 0.0 {
                normal = [-normal[0], -normal[1], -normal[2]];
            }
            best = Some((t, tri, normal));
        }
    }
    match best {
        None => miss,
        Some((t, tri, normal)) => RayCastResult {
            success: true,
            location: [
                origin[0] + dir[0] * t,
                origin[1] + dir[1] * t,
                origin[2] + dir[2] * t,
            ],
            normal,
            index: tri.index,
            object: Some(tri.object),
            matrix: tri.object_matrix,
        },
    }
}

impl Scene {
    /// `sequence_editor_create` (`seq::editing_ensure`): idempotent.
    pub fn sequence_editor_create(&mut self) -> bool {
        self.has_sequence_editor = true;
        true
    }

    /// `sequence_editor_clear` (`rna_Scene_sequencer_editing_free`).
    pub fn sequence_editor_clear(&mut self) {
        self.has_sequence_editor = false;
        self.events.push("seq::editing_free(do_id_user=true)".to_string());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn function_definitions() {
        let scene = struct_def("Scene").unwrap();
        let names: Vec<&str> = scene.functions.iter().map(|f| f.identifier).collect();
        assert_eq!(
            names,
            ["frame_set", "uvedit_aspect", "ray_cast", "sequence_editor_create", "sequence_editor_clear"]
        );
        let frame_set = &scene.functions[0];
        assert_eq!(frame_set.call, "rna_Scene_frame_set");
        assert!(frame_set.flags.contains(&"use_main"));
        assert_eq!(frame_set.params[0].range_raw, "MINAFRAME, MAXFRAME");
        let ray = &scene.functions[2];
        let distance = ray.params.iter().find(|p| p.identifier == "distance").unwrap();
        assert_eq!(distance.default_raw, "BVH_RAYCAST_DIST_MAX");
        let render = struct_def("SceneRender").unwrap();
        let frame_path = &render.functions[0];
        assert_eq!(frame_path.params[0].default_raw, "INT_MIN");
        assert!(frame_path.flags.contains(&"use_self_id"));
        assert!(frame_path.flags.contains(&"use_reports"));
    }

    #[test]
    fn frame_set_clamps_and_notifies() {
        let mut scene = Scene {
            view_layers: vec!["ViewLayer".to_string()],
            camera_switched: true,
            ..Default::default()
        };
        scene.frame_set(10, 0.5, false);
        assert_eq!(scene.frame, 10.5);
        assert!(scene.events.iter().any(|e| e.contains("graph_update")));
        assert!(scene.events.iter().any(|e| e.contains("scene_sync")));
        assert!(scene.events.iter().any(|e| e.contains("NC_WINDOW")));
        scene.events.clear();
        scene.frame_set(MAXFRAME + 100, 0.0, true);
        assert_eq!(scene.frame, MAXFRAME as f64);
        assert!(!scene.events.iter().any(|e| e.contains("NC_WINDOW")));
    }

    #[test]
    fn uvedit_aspect_rules() {
        let base = UvEditObject { is_mesh: true, is_edit_mode: true, has_uvs: true, uv_aspect: [2.0, 1.0] };
        assert_eq!(uvedit_aspect(&base), [2.0, 1.0]);
        assert_eq!(uvedit_aspect(&UvEditObject { is_edit_mode: false, ..base }), [1.0, 1.0]);
        assert_eq!(uvedit_aspect(&UvEditObject { has_uvs: false, ..base }), [1.0, 1.0]);
        assert_eq!(uvedit_aspect(&UvEditObject { is_mesh: false, ..base }), [1.0, 1.0]);
    }

    #[test]
    fn frame_path_stills_and_movie() {
        let render = SceneRender {
            filepath: "/tmp/render_####".to_string(),
            current_frame: 7,
            use_extension: true,
            view_suffixes: vec![("left".to_string(), "_L".to_string())],
            ..Default::default()
        };
        let expand = |path: &str, _frame: i32, _preview: bool| Ok(path.to_string());
        assert_eq!(
            render.frame_path(i32::MIN, false, "left", ".png", expand).unwrap(),
            "/tmp/render_0007_L.png"
        );
        assert_eq!(
            render.frame_path(42, false, "missing", ".png", expand).unwrap(),
            "/tmp/render_0042.png"
        );
        let movie = SceneRender { is_movie: true, ..render.clone() };
        assert_eq!(
            movie.frame_path(1, true, "left", ".mp4", expand).unwrap(),
            "/tmp/render_####_L"
        );
    }

    #[test]
    fn ray_cast_hit_and_miss() {
        let tri = RayTriangle {
            vertices: [[-1.0, -1.0, 0.0], [1.0, -1.0, 0.0], [0.0, 1.0, 0.0]],
            object: 3,
            index: 5,
            object_matrix: IDENTITY_MATRIX,
        };
        let hit = ray_cast(&[tri], [0.0, 0.0, 2.0], [0.0, 0.0, -2.0], BVH_RAYCAST_DIST_MAX);
        assert!(hit.success);
        assert_eq!(hit.location, [0.0, 0.0, 0.0]);
        assert_eq!(hit.normal, [0.0, 0.0, 1.0]);
        assert_eq!(hit.index, 5);
        assert_eq!(hit.object, Some(3));
        let miss = ray_cast(&[tri], [5.0, 5.0, 2.0], [0.0, 0.0, -1.0], 10.0);
        assert!(!miss.success);
        assert_eq!(miss.location, [0.0; 3]);
        assert_eq!(miss.matrix, IDENTITY_MATRIX);
        // Beyond the distance limit is a miss too.
        assert!(!ray_cast(&[tri], [0.0, 0.0, 2.0], [0.0, 0.0, -1.0], 1.0).success);
    }

    #[test]
    fn sequence_editor_lifecycle() {
        let mut scene = Scene::default();
        assert!(scene.sequence_editor_create());
        assert!(scene.has_sequence_editor);
        assert!(scene.sequence_editor_create());
        scene.sequence_editor_clear();
        assert!(!scene.has_sequence_editor);
    }
}

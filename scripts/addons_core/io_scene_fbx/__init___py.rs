//! FBX import/export operators: bl_info, full property tables and panel
//! layout as data, plus execute-planning logic.
//! SPDX-License-Identifier: GPL-2.0-or-later
use std::path::PathBuf;
pub const ORIGINAL_PATH: &str = "scripts/addons_core/io_scene_fbx/__init__.py";
pub const ORIGINAL_LINES: u32 = 752;
pub const STATUS: &str = "written-partial: bpy operator registration, orientation_helper axis properties, file-handler menus and layout drawing are data/caller responsibilities; import_fbx/export_fbx_bin execution is the caller's";

pub struct BlInfo {
    pub name: &'static str, pub author: &'static str,
    pub version: (u32, u32, u32), pub blender: (u32, u32, u32),
    pub location: &'static str, pub description: &'static str,
    pub warning: &'static str, pub doc_url: &'static str,
    pub support: &'static str, pub category: &'static str,
}
pub const BL_INFO: BlInfo = BlInfo {
    name: "FBX format", author: "Blender Foundation",
    version: (5, 15, 0), blender: (5, 0, 0),
    location: "File > Import-Export",
    description: "FBX IO meshes, UVs, vertex colors, materials, textures, cameras, lamps and actions",
    warning: "",
    doc_url: "{BLENDER_MANUAL_URL}/addons/import_export/scene_fbx.html",
    support: "OFFICIAL", category: "Import-Export",
};

/// One bpy property definition. `default`/`options` keep the original
/// literal text; min/max are NaN when unset in the original.
pub struct PropertyDef {
    pub identifier: &'static str, pub kind: &'static str,
    pub name: &'static str, pub description: &'static str,
    pub default: &'static str,
    pub items: &'static [(&'static str, &'static str, &'static str)],
    pub min: f64, pub max: f64, pub soft_min: f64, pub soft_max: f64,
    pub subtype: &'static str, pub options: &'static str,
}

pub struct OperatorDef {
    pub class_name: &'static str, pub bl_idname: &'static str,
    pub bl_label: &'static str, pub bl_options: &'static [&'static str],
    pub doc: &'static str, pub filename_ext: &'static str,
    /// orientation_helper(axis_forward, axis_up)
    pub axis_forward: &'static str, pub axis_up: &'static str,
    pub properties: &'static [PropertyDef],
}

pub const IMPORT_PROPERTIES: &[PropertyDef] = &[
    PropertyDef { identifier: "directory", kind: "StringProperty", name: "", description: "", default: "", items: &[], min: f64::NAN, max: f64::NAN, soft_min: f64::NAN, soft_max: f64::NAN, subtype: "DIR_PATH", options: "{'SKIP_PRESET', 'HIDDEN'}" },
    PropertyDef { identifier: "filter_glob", kind: "StringProperty", name: "", description: "", default: "*.fbx", items: &[], min: f64::NAN, max: f64::NAN, soft_min: f64::NAN, soft_max: f64::NAN, subtype: "", options: "{'HIDDEN'}" },
    PropertyDef { identifier: "files", kind: "CollectionProperty", name: "File Path", description: "", default: "", items: &[], min: f64::NAN, max: f64::NAN, soft_min: f64::NAN, soft_max: f64::NAN, subtype: "", options: "{'SKIP_PRESET', 'HIDDEN'}" },
    PropertyDef { identifier: "ui_tab", kind: "EnumProperty", name: "ui_tab", description: "Import options categories", default: "", items: &[("MAIN", "Main", "Main basic settings"), ("ARMATURE", "Armatures", "Armature-related settings")], min: f64::NAN, max: f64::NAN, soft_min: f64::NAN, soft_max: f64::NAN, subtype: "", options: "" },
    PropertyDef { identifier: "use_manual_orientation", kind: "BoolProperty", name: "Manual Orientation", description: "Specify orientation and scale, instead of using embedded data in FBX file", default: "False", items: &[], min: f64::NAN, max: f64::NAN, soft_min: f64::NAN, soft_max: f64::NAN, subtype: "", options: "" },
    PropertyDef { identifier: "global_scale", kind: "FloatProperty", name: "Scale", description: "", default: "1.0", items: &[], min: 0.001, max: 1000.0, soft_min: f64::NAN, soft_max: f64::NAN, subtype: "", options: "" },
    PropertyDef { identifier: "bake_space_transform", kind: "BoolProperty", name: "Apply Transform", description: "Bake space transform into object data, avoids getting unwanted rotations to objects when target space is not aligned with Blender's space (WARNING! experimental option, use at own risk, known to be broken with armatures/animations)", default: "False", items: &[], min: f64::NAN, max: f64::NAN, soft_min: f64::NAN, soft_max: f64::NAN, subtype: "", options: "" },
    PropertyDef { identifier: "use_custom_normals", kind: "BoolProperty", name: "Custom Normals", description: "Import custom normals, if available (otherwise Blender will recompute them)", default: "True", items: &[], min: f64::NAN, max: f64::NAN, soft_min: f64::NAN, soft_max: f64::NAN, subtype: "", options: "" },
    PropertyDef { identifier: "colors_type", kind: "EnumProperty", name: "Vertex Colors", description: "Import vertex color attributes", default: "SRGB", items: &[("NONE", "None", "Do not import color attributes"), ("SRGB", "sRGB", "Expect file colors in sRGB color space"), ("LINEAR", "Linear", "Expect file colors in linear color space")], min: f64::NAN, max: f64::NAN, soft_min: f64::NAN, soft_max: f64::NAN, subtype: "", options: "" },
    PropertyDef { identifier: "use_image_search", kind: "BoolProperty", name: "Image Search", description: "Search subdirs for any associated images (WARNING: may be slow)", default: "True", items: &[], min: f64::NAN, max: f64::NAN, soft_min: f64::NAN, soft_max: f64::NAN, subtype: "", options: "" },
    PropertyDef { identifier: "use_alpha_decals", kind: "BoolProperty", name: "Alpha Decals", description: "Treat materials with alpha as decals (no shadow casting)", default: "False", items: &[], min: f64::NAN, max: f64::NAN, soft_min: f64::NAN, soft_max: f64::NAN, subtype: "", options: "" },
    PropertyDef { identifier: "decal_offset", kind: "FloatProperty", name: "Decal Offset", description: "Displace geometry of alpha meshes", default: "0.0", items: &[], min: 0.0, max: 1.0, soft_min: f64::NAN, soft_max: f64::NAN, subtype: "", options: "" },
    PropertyDef { identifier: "use_anim", kind: "BoolProperty", name: "Import Animation", description: "Import FBX animation", default: "True", items: &[], min: f64::NAN, max: f64::NAN, soft_min: f64::NAN, soft_max: f64::NAN, subtype: "", options: "" },
    PropertyDef { identifier: "anim_offset", kind: "FloatProperty", name: "Animation Offset", description: "Offset to apply to animation during import, in frames", default: "1.0", items: &[], min: f64::NAN, max: f64::NAN, soft_min: f64::NAN, soft_max: f64::NAN, subtype: "", options: "" },
    PropertyDef { identifier: "use_subsurf", kind: "BoolProperty", name: "Subdivision Data", description: "Import FBX subdivision information as subdivision surface modifiers", default: "False", items: &[], min: f64::NAN, max: f64::NAN, soft_min: f64::NAN, soft_max: f64::NAN, subtype: "", options: "" },
    PropertyDef { identifier: "use_custom_props", kind: "BoolProperty", name: "Custom Properties", description: "Import user properties as custom properties", default: "True", items: &[], min: f64::NAN, max: f64::NAN, soft_min: f64::NAN, soft_max: f64::NAN, subtype: "", options: "" },
    PropertyDef { identifier: "use_custom_props_enum_as_string", kind: "BoolProperty", name: "Import Enums As Strings", description: "Store enumeration values as strings", default: "True", items: &[], min: f64::NAN, max: f64::NAN, soft_min: f64::NAN, soft_max: f64::NAN, subtype: "", options: "" },
    PropertyDef { identifier: "ignore_leaf_bones", kind: "BoolProperty", name: "Ignore Leaf Bones", description: "Ignore the last bone at the end of each chain (used to mark the length of the previous bone)", default: "False", items: &[], min: f64::NAN, max: f64::NAN, soft_min: f64::NAN, soft_max: f64::NAN, subtype: "", options: "" },
    PropertyDef { identifier: "force_connect_children", kind: "BoolProperty", name: "Force Connect Children", description: "Force connection of children bones to their parent, even if their computed head/tail positions do not match (can be useful with pure-joints-type armatures)", default: "False", items: &[], min: f64::NAN, max: f64::NAN, soft_min: f64::NAN, soft_max: f64::NAN, subtype: "", options: "" },
    PropertyDef { identifier: "automatic_bone_orientation", kind: "BoolProperty", name: "Automatic Bone Orientation", description: "Try to align the major bone axis with the bone children", default: "False", items: &[], min: f64::NAN, max: f64::NAN, soft_min: f64::NAN, soft_max: f64::NAN, subtype: "", options: "" },
    PropertyDef { identifier: "primary_bone_axis", kind: "EnumProperty", name: "Primary Bone Axis", description: "", default: "Y", items: &[("X", "X Axis", ""), ("Y", "Y Axis", ""), ("Z", "Z Axis", ""), ("-X", "-X Axis", ""), ("-Y", "-Y Axis", ""), ("-Z", "-Z Axis", "")], min: f64::NAN, max: f64::NAN, soft_min: f64::NAN, soft_max: f64::NAN, subtype: "", options: "" },
    PropertyDef { identifier: "secondary_bone_axis", kind: "EnumProperty", name: "Secondary Bone Axis", description: "", default: "X", items: &[("X", "X Axis", ""), ("Y", "Y Axis", ""), ("Z", "Z Axis", ""), ("-X", "-X Axis", ""), ("-Y", "-Y Axis", ""), ("-Z", "-Z Axis", "")], min: f64::NAN, max: f64::NAN, soft_min: f64::NAN, soft_max: f64::NAN, subtype: "", options: "" },
    PropertyDef { identifier: "use_prepost_rot", kind: "BoolProperty", name: "Use Pre/Post Rotation", description: "Use pre/post rotation from FBX transform (you may have to disable that in some cases)", default: "True", items: &[], min: f64::NAN, max: f64::NAN, soft_min: f64::NAN, soft_max: f64::NAN, subtype: "", options: "" },
    PropertyDef { identifier: "mtl_name_collision_mode", kind: "EnumProperty", name: "Material Name Collision", description: "Behavior when the name of an imported material conflicts with an existing material", default: "MAKE_UNIQUE", items: &[("MAKE_UNIQUE", "Make Unique", "Import each FBX material as a unique Blender material"), ("REFERENCE_EXISTING", "Reference Existing", "If a material with the same name already exists, reference that instead of importing")], min: f64::NAN, max: f64::NAN, soft_min: f64::NAN, soft_max: f64::NAN, subtype: "", options: "" },
];
pub const EXPORT_PROPERTIES: &[PropertyDef] = &[
    PropertyDef { identifier: "filter_glob", kind: "StringProperty", name: "", description: "", default: "*.fbx", items: &[], min: f64::NAN, max: f64::NAN, soft_min: f64::NAN, soft_max: f64::NAN, subtype: "", options: "{'HIDDEN'}" },
    PropertyDef { identifier: "use_selection", kind: "BoolProperty", name: "Selected Objects", description: "Export selected and visible objects only", default: "False", items: &[], min: f64::NAN, max: f64::NAN, soft_min: f64::NAN, soft_max: f64::NAN, subtype: "", options: "" },
    PropertyDef { identifier: "use_visible", kind: "BoolProperty", name: "Visible Objects", description: "Export visible objects only", default: "False", items: &[], min: f64::NAN, max: f64::NAN, soft_min: f64::NAN, soft_max: f64::NAN, subtype: "", options: "" },
    PropertyDef { identifier: "use_active_collection", kind: "BoolProperty", name: "Active Collection", description: "Export only objects from the active collection (and its children)", default: "False", items: &[], min: f64::NAN, max: f64::NAN, soft_min: f64::NAN, soft_max: f64::NAN, subtype: "", options: "" },
    PropertyDef { identifier: "collection", kind: "StringProperty", name: "Source Collection", description: "Export only objects from this collection (and its children)", default: "", items: &[], min: f64::NAN, max: f64::NAN, soft_min: f64::NAN, soft_max: f64::NAN, subtype: "", options: "" },
    PropertyDef { identifier: "global_scale", kind: "FloatProperty", name: "Scale", description: "Scale all data (Some importers do not support scaled armatures!)", default: "1.0", items: &[], min: 0.001, max: 1000.0, soft_min: 0.01, soft_max: 1000.0, subtype: "", options: "" },
    PropertyDef { identifier: "apply_unit_scale", kind: "BoolProperty", name: "Apply Unit", description: "Take into account current Blender units settings (if unset, raw Blender Units values are used as-is)", default: "True", items: &[], min: f64::NAN, max: f64::NAN, soft_min: f64::NAN, soft_max: f64::NAN, subtype: "", options: "" },
    PropertyDef { identifier: "apply_scale_options", kind: "EnumProperty", name: "Apply Scalings", description: "How to apply custom and units scalings in generated FBX file (Blender uses FBX scale to detect units on import, but many other applications do not handle the same way)", default: "", items: &[("FBX_SCALE_NONE", "All Local", "Apply custom scaling and units scaling to each object transformation, FBX scale remains at 1.0"), ("FBX_SCALE_UNITS", "FBX Units Scale", "Apply custom scaling to each object transformation, and units scaling to FBX scale"), ("FBX_SCALE_CUSTOM", "FBX Custom Scale", "Apply custom scaling to FBX scale, and units scaling to each object transformation"), ("FBX_SCALE_ALL", "FBX All", "Apply custom scaling and units scaling to FBX scale")], min: f64::NAN, max: f64::NAN, soft_min: f64::NAN, soft_max: f64::NAN, subtype: "", options: "" },
    PropertyDef { identifier: "use_space_transform", kind: "BoolProperty", name: "Use Space Transform", description: "Apply global space transform to the object rotations. When disabled only the axis space is written to the file and all object transforms are left as-is", default: "True", items: &[], min: f64::NAN, max: f64::NAN, soft_min: f64::NAN, soft_max: f64::NAN, subtype: "", options: "" },
    PropertyDef { identifier: "bake_space_transform", kind: "BoolProperty", name: "Apply Transform", description: "Bake space transform into object data, avoids getting unwanted rotations to objects when target space is not aligned with Blender's space (WARNING! experimental option, use at own risk, known to be broken with armatures/animations)", default: "False", items: &[], min: f64::NAN, max: f64::NAN, soft_min: f64::NAN, soft_max: f64::NAN, subtype: "", options: "" },
    PropertyDef { identifier: "object_types", kind: "EnumProperty", name: "Object Types", description: "Which kind of object to export", default: "{ARMATURE, CAMERA, EMPTY, LIGHT, MESH, OTHER}", items: &[("EMPTY", "Empty", ""), ("CAMERA", "Camera", ""), ("LIGHT", "Lamp", ""), ("ARMATURE", "Armature", "WARNING: not supported in dupli/group instances"), ("MESH", "Mesh", ""), ("OTHER", "Other", "Other geometry types, like curve, meta-ball, etc. (converted to meshes)")], min: f64::NAN, max: f64::NAN, soft_min: f64::NAN, soft_max: f64::NAN, subtype: "", options: "{'ENUM_FLAG'}" },
    PropertyDef { identifier: "use_mesh_modifiers", kind: "BoolProperty", name: "Apply Modifiers", description: "Apply modifiers to mesh objects (except Armature ones) - WARNING: prevents exporting shape keys", default: "True", items: &[], min: f64::NAN, max: f64::NAN, soft_min: f64::NAN, soft_max: f64::NAN, subtype: "", options: "" },
    PropertyDef { identifier: "use_mesh_modifiers_render", kind: "BoolProperty", name: "Use Modifiers Render Setting", description: "Use render settings when applying modifiers to mesh objects (DISABLED in Blender 2.8)", default: "True", items: &[], min: f64::NAN, max: f64::NAN, soft_min: f64::NAN, soft_max: f64::NAN, subtype: "", options: "" },
    PropertyDef { identifier: "mesh_smooth_type", kind: "EnumProperty", name: "Smoothing", description: "Export smoothing information (prefer 'Normals Only' option if your target importer understands custom normals)", default: "OFF", items: &[("OFF", "Normals Only", "Export only normals instead of writing edge or face smoothing data"), ("FACE", "Face", "Write face smoothing"), ("EDGE", "Edge", "Write edge smoothing"), ("SMOOTH_GROUP", "Smoothing Groups", "Write face smoothing groups")], min: f64::NAN, max: f64::NAN, soft_min: f64::NAN, soft_max: f64::NAN, subtype: "", options: "" },
    PropertyDef { identifier: "colors_type", kind: "EnumProperty", name: "Vertex Colors", description: "Export vertex color attributes", default: "SRGB", items: &[("NONE", "None", "Do not export color attributes"), ("SRGB", "sRGB", "Export colors in sRGB color space"), ("LINEAR", "Linear", "Export colors in linear color space")], min: f64::NAN, max: f64::NAN, soft_min: f64::NAN, soft_max: f64::NAN, subtype: "", options: "" },
    PropertyDef { identifier: "prioritize_active_color", kind: "BoolProperty", name: "Prioritize Active Color", description: "Make sure active color will be exported first. Could be important since some other software can discard other color attributes besides the first one", default: "False", items: &[], min: f64::NAN, max: f64::NAN, soft_min: f64::NAN, soft_max: f64::NAN, subtype: "", options: "" },
    PropertyDef { identifier: "use_subsurf", kind: "BoolProperty", name: "Export Subdivision Surface", description: "Export the last Catmull-Rom subdivision modifier as FBX subdivision (does not apply the modifier even if 'Apply Modifiers' is enabled)", default: "False", items: &[], min: f64::NAN, max: f64::NAN, soft_min: f64::NAN, soft_max: f64::NAN, subtype: "", options: "" },
    PropertyDef { identifier: "use_mesh_edges", kind: "BoolProperty", name: "Loose Edges", description: "Export loose edges (as two-vertices polygons)", default: "False", items: &[], min: f64::NAN, max: f64::NAN, soft_min: f64::NAN, soft_max: f64::NAN, subtype: "", options: "" },
    PropertyDef { identifier: "use_tspace", kind: "BoolProperty", name: "Tangent Space", description: "Add binormal and tangent vectors, together with normal they form the tangent space (will only work correctly with tris/quads only meshes!)", default: "False", items: &[], min: f64::NAN, max: f64::NAN, soft_min: f64::NAN, soft_max: f64::NAN, subtype: "", options: "" },
    PropertyDef { identifier: "use_triangles", kind: "BoolProperty", name: "Triangulate Faces", description: "Convert all faces to triangles", default: "False", items: &[], min: f64::NAN, max: f64::NAN, soft_min: f64::NAN, soft_max: f64::NAN, subtype: "", options: "" },
    PropertyDef { identifier: "use_custom_props", kind: "BoolProperty", name: "Custom Properties", description: "Export custom properties", default: "False", items: &[], min: f64::NAN, max: f64::NAN, soft_min: f64::NAN, soft_max: f64::NAN, subtype: "", options: "" },
    PropertyDef { identifier: "add_leaf_bones", kind: "BoolProperty", name: "Add Leaf Bones", description: "Append a final bone to the end of each chain to specify last bone length (use this when you intend to edit the armature from exported data)", default: "True", items: &[], min: f64::NAN, max: f64::NAN, soft_min: f64::NAN, soft_max: f64::NAN, subtype: "", options: "" },
    PropertyDef { identifier: "primary_bone_axis", kind: "EnumProperty", name: "Primary Bone Axis", description: "", default: "Y", items: &[("X", "X Axis", ""), ("Y", "Y Axis", ""), ("Z", "Z Axis", ""), ("-X", "-X Axis", ""), ("-Y", "-Y Axis", ""), ("-Z", "-Z Axis", "")], min: f64::NAN, max: f64::NAN, soft_min: f64::NAN, soft_max: f64::NAN, subtype: "", options: "" },
    PropertyDef { identifier: "secondary_bone_axis", kind: "EnumProperty", name: "Secondary Bone Axis", description: "", default: "X", items: &[("X", "X Axis", ""), ("Y", "Y Axis", ""), ("Z", "Z Axis", ""), ("-X", "-X Axis", ""), ("-Y", "-Y Axis", ""), ("-Z", "-Z Axis", "")], min: f64::NAN, max: f64::NAN, soft_min: f64::NAN, soft_max: f64::NAN, subtype: "", options: "" },
    PropertyDef { identifier: "use_armature_deform_only", kind: "BoolProperty", name: "Only Deform Bones", description: "Only write deforming bones (and non-deforming ones when they have deforming children)", default: "False", items: &[], min: f64::NAN, max: f64::NAN, soft_min: f64::NAN, soft_max: f64::NAN, subtype: "", options: "" },
    PropertyDef { identifier: "armature_nodetype", kind: "EnumProperty", name: "Armature FBXNode Type", description: "FBX type of node (object) used to represent Blender's armatures (use the Null type unless you experience issues with the other app, as other choices may not import back perfectly into Blender...)", default: "NULL", items: &[("NULL", "Null", "'Null' FBX node, similar to Blender's Empty (default)"), ("ROOT", "Root", "'Root' FBX node, supposed to be the root of chains of bones..."), ("LIMBNODE", "LimbNode", "'LimbNode' FBX node, a regular joint between two bones...")], min: f64::NAN, max: f64::NAN, soft_min: f64::NAN, soft_max: f64::NAN, subtype: "", options: "" },
    PropertyDef { identifier: "bake_anim", kind: "BoolProperty", name: "Baked Animation", description: "Export baked keyframe animation", default: "True", items: &[], min: f64::NAN, max: f64::NAN, soft_min: f64::NAN, soft_max: f64::NAN, subtype: "", options: "" },
    PropertyDef { identifier: "bake_anim_use_all_bones", kind: "BoolProperty", name: "Key All Bones", description: "Force exporting at least one key of animation for all bones (needed with some target applications, like UE4)", default: "True", items: &[], min: f64::NAN, max: f64::NAN, soft_min: f64::NAN, soft_max: f64::NAN, subtype: "", options: "" },
    PropertyDef { identifier: "bake_anim_use_nla_strips", kind: "BoolProperty", name: "NLA Strips", description: "Export each non-muted NLA strip as a separated FBX's AnimStack, if any, instead of global scene animation", default: "True", items: &[], min: f64::NAN, max: f64::NAN, soft_min: f64::NAN, soft_max: f64::NAN, subtype: "", options: "" },
    PropertyDef { identifier: "bake_anim_use_all_actions", kind: "BoolProperty", name: "All Actions", description: "Export each action as a separated FBX's AnimStack, instead of global scene animation (note that animated objects will get all actions compatible with them, others will get no animation at all)", default: "True", items: &[], min: f64::NAN, max: f64::NAN, soft_min: f64::NAN, soft_max: f64::NAN, subtype: "", options: "" },
    PropertyDef { identifier: "bake_anim_force_startend_keying", kind: "BoolProperty", name: "Force Start/End Keying", description: "Always add a keyframe at start and end of actions for animated channels", default: "True", items: &[], min: f64::NAN, max: f64::NAN, soft_min: f64::NAN, soft_max: f64::NAN, subtype: "", options: "" },
    PropertyDef { identifier: "bake_anim_step", kind: "FloatProperty", name: "Sampling Rate", description: "How often to evaluate animated values (in frames)", default: "1.0", items: &[], min: 0.01, max: 100.0, soft_min: 0.1, soft_max: 10.0, subtype: "", options: "" },
    PropertyDef { identifier: "bake_anim_simplify_factor", kind: "FloatProperty", name: "Simplify", description: "How much to simplify baked values (0.0 to disable, the higher the more simplified)", default: "1.0", items: &[], min: 0.0, max: 100.0, soft_min: 0.0, soft_max: 10.0, subtype: "", options: "" },
    PropertyDef { identifier: "path_mode", kind: "path_reference_mode", name: "", description: "", default: "", items: &[], min: f64::NAN, max: f64::NAN, soft_min: f64::NAN, soft_max: f64::NAN, subtype: "", options: "" },
    PropertyDef { identifier: "embed_textures", kind: "BoolProperty", name: "Embed Textures", description: "Embed textures in FBX binary file (only for \"Copy\" path mode!)", default: "False", items: &[], min: f64::NAN, max: f64::NAN, soft_min: f64::NAN, soft_max: f64::NAN, subtype: "", options: "" },
    PropertyDef { identifier: "batch_mode", kind: "EnumProperty", name: "Batch Mode", description: "", default: "", items: &[("OFF", "Off", "Active scene to file"), ("SCENE", "Scene", "Each scene as a file"), ("COLLECTION", "Collection", "Each collection (data-block ones) as a file, does not include content of children collections"), ("SCENE_COLLECTION", "Scene Collections", "Each collection (including master, non-data-block ones) of each scene as a file, including content from children collections"), ("ACTIVE_SCENE_COLLECTION", "Active Scene Collections", "Each collection (including master, non-data-block one) of the active scene as a file, including content from children collections")], min: f64::NAN, max: f64::NAN, soft_min: f64::NAN, soft_max: f64::NAN, subtype: "", options: "" },
    PropertyDef { identifier: "use_batch_own_dir", kind: "BoolProperty", name: "Batch Own Dir", description: "Create a dir for each exported file", default: "True", items: &[], min: f64::NAN, max: f64::NAN, soft_min: f64::NAN, soft_max: f64::NAN, subtype: "", options: "" },
    PropertyDef { identifier: "use_metadata", kind: "BoolProperty", name: "Use Metadata", description: "", default: "True", items: &[], min: f64::NAN, max: f64::NAN, soft_min: f64::NAN, soft_max: f64::NAN, subtype: "", options: "{'HIDDEN'}" },
];

pub const IMPORT_FBX: OperatorDef = OperatorDef {
    class_name: "ImportFBX", bl_idname: "import_scene.fbx", bl_label: "Import FBX",
    bl_options: &["UNDO", "PRESET"], doc: "Load a FBX file", filename_ext: ".fbx",
    axis_forward: "-Z", axis_up: "Y", properties: IMPORT_PROPERTIES,
};
pub const EXPORT_FBX: OperatorDef = OperatorDef {
    class_name: "ExportFBX", bl_idname: "export_scene.fbx", bl_label: "Export FBX",
    bl_options: &["UNDO", "PRESET"], doc: "Write a FBX file", filename_ext: ".fbx",
    axis_forward: "-Z", axis_up: "Y", properties: EXPORT_PROPERTIES,
};
pub const CLASSES: &[&str] = &["ImportFBX", "ExportFBX"];
pub const MENU_IMPORT: &str = "TOPBAR_MT_file_import";
pub const MENU_EXPORT: &str = "TOPBAR_MT_file_export";
/// Menu entry text: FileHandler label for IO_FH_fbx; import adds " (Legacy)".
pub const FILE_HANDLER: &str = "IO_FH_fbx";

/// A UI panel: (panel id, header label, default_closed, property rows).
/// Rows keep original order; conditional/enabled state is in `notes`.
pub struct PanelDef {
    pub id: &'static str, pub label: &'static str, pub default_closed: bool,
    pub props: &'static [&'static str], pub notes: &'static str,
}
pub const IMPORT_PANELS: &[PanelDef] = &[
    PanelDef { id: "FBX_import_include", label: "Include", default_closed: false,
        props: &["use_custom_normals", "use_subsurf", "use_custom_props",
                 "use_custom_props_enum_as_string", "use_image_search", "colors_type"],
        notes: "enum-as-string row enabled only when use_custom_props" },
    PanelDef { id: "FBX_import_transform", label: "Transform", default_closed: false,
        props: &["global_scale", "decal_offset", "bake_space_transform", "use_prepost_rot"],
        notes: "bake_space_transform row has STATUS_ERROR icon label; then orientation sub-panel" },
    PanelDef { id: "FBX_import_transform_manual_orientation", label: "Manual Orientation", default_closed: false,
        props: &["use_manual_orientation", "axis_forward", "axis_up"],
        notes: "header checkbox use_manual_orientation; body enabled only when set" },
    PanelDef { id: "FBX_import_material", label: "Materials", default_closed: true,
        props: &["mtl_name_collision_mode"], notes: "" },
    PanelDef { id: "FBX_import_animation", label: "Animation", default_closed: true,
        props: &["use_anim", "anim_offset"],
        notes: "header checkbox use_anim; body enabled only when set" },
    PanelDef { id: "FBX_import_armature", label: "Armature", default_closed: true,
        props: &["ignore_leaf_bones", "force_connect_children", "automatic_bone_orientation",
                 "primary_bone_axis", "secondary_bone_axis"],
        notes: "bone axes column disabled when automatic_bone_orientation" },
];
pub const EXPORT_PANELS: &[PanelDef] = &[
    PanelDef { id: "", label: "", default_closed: false,
        props: &["path_mode", "embed_textures", "batch_mode", "use_batch_own_dir"],
        notes: "export_main: embed row enabled only for path_mode COPY, icon PACKAGE/UGLYPACKAGE; batch row only in file browser, use_batch_own_dir icon NEWFOLDER" },
    PanelDef { id: "FBX_export_include", label: "Include", default_closed: false,
        props: &["use_selection", "use_visible", "use_active_collection", "object_types", "use_custom_props"],
        notes: "'Limit to' column enabled only when batch_mode OFF; limit rows only in file browser" },
    PanelDef { id: "FBX_export_transform", label: "Transform", default_closed: false,
        props: &["global_scale", "apply_scale_options", "axis_forward", "axis_up",
                 "apply_unit_scale", "use_space_transform", "bake_space_transform"],
        notes: "bake_space_transform row has STATUS_ERROR icon label" },
    PanelDef { id: "FBX_export_geometry", label: "Geometry", default_closed: true,
        props: &["mesh_smooth_type", "use_subsurf", "use_mesh_modifiers", "use_mesh_edges",
                 "use_triangles", "use_tspace", "colors_type", "prioritize_active_color"],
        notes: "use_mesh_modifiers_render row commented out upstream" },
    PanelDef { id: "FBX_export_armature", label: "Armature", default_closed: true,
        props: &["primary_bone_axis", "secondary_bone_axis", "armature_nodetype",
                 "use_armature_deform_only", "add_leaf_bones"], notes: "" },
    PanelDef { id: "FBX_export_bake_animation", label: "Animation", default_closed: true,
        props: &["bake_anim", "bake_anim_use_all_bones", "bake_anim_use_nla_strips",
                 "bake_anim_use_all_actions", "bake_anim_force_startend_keying",
                 "bake_anim_step", "bake_anim_simplify_factor"],
        notes: "header checkbox bake_anim; body enabled only when set" },
];

/// Keywords ignored when forwarding operator properties (as_keywords).
pub const IMPORT_IGNORE_KEYWORDS: &[&str] = &["filter_glob", "directory", "ui_tab", "filepath", "files"];
pub const EXPORT_IGNORE_KEYWORDS: &[&str] = &["check_existing", "filter_glob", "ui_tab"];

/// Import execute(): one load per selected file (joined to directory), or
/// the single filepath. Result is FINISHED if any load finished.
pub fn import_execute_paths(directory: &str, files: &[&str], filepath: &str) -> Vec<PathBuf> {
    if files.is_empty() {
        vec![PathBuf::from(filepath)]
    } else {
        files.iter().map(|f| PathBuf::from(directory).join(f)).collect()
    }
}
pub fn import_execute_result(results: &[&str]) -> &'static str {
    if results.iter().any(|r| *r == "FINISHED") { "FINISHED" } else { "CANCELLED" }
}
/// Export check_extension property: only in non-batch mode.
pub fn export_check_extension(batch_mode: &str) -> bool {
    batch_mode == "OFF"
}
/// Export execute() guard + global-matrix choice.
pub fn export_global_matrix_kind(filepath: &str, use_space_transform: bool) -> Result<&'static str, String> {
    if filepath.is_empty() {
        return Err("filepath not set".into());
    }
    Ok(if use_space_transform { "axis_conversion(axis_forward, axis_up)" } else { "identity" })
}
pub fn property<'a>(op: &'a OperatorDef, identifier: &str) -> Option<&'a PropertyDef> {
    op.properties.iter().find(|p| p.identifier == identifier)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tables_and_planning() {
        assert_eq!(IMPORT_FBX.properties.len(), 24);
        assert_eq!(EXPORT_FBX.properties.len(), 38);
        assert_eq!(property(&EXPORT_FBX, "mesh_smooth_type").unwrap().default, "OFF");
        assert_eq!(property(&IMPORT_FBX, "primary_bone_axis").unwrap().items.len(), 6);
        assert_eq!(import_execute_paths("/d", &["a.fbx", "b.fbx"], "").len(), 2);
        assert_eq!(import_execute_result(&["CANCELLED", "FINISHED"]), "FINISHED");
        assert!(export_check_extension("OFF"));
        assert!(export_global_matrix_kind("", true).is_err());
    }
}

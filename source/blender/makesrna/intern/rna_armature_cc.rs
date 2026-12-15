// RNA definitions and accessors for armatures, bones, edit bones and bone collections.
// Self-contained port: local stand-in types replace the real RNA runtime.

pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_armature.cc";
pub const ORIGINAL_LINES: usize = 2449;
pub const STATUS: &str = "written-partial: depsgraph/notifiers, library-override apply, IDProperty storage, edit-bone matrix conversion, mirror editing, pose-channel B-Bone handle rebuild and animdata common properties are stand-ins or omitted";

/// One RNA struct definition registered by this file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StructDef { pub name: &'static str, pub base: &'static str }
/// One RNA property (or function/parameter) definition. Range, soft-range and
/// default keep the source expression text so constants such as FLT_MAX stay exact.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PropDef {
    pub struct_name: &'static str, pub kind: &'static str,
    pub identifier: &'static str, pub label: &'static str,
    pub description: &'static str, pub sdna: &'static str,
    pub range: &'static str, pub soft_range: &'static str,
    pub default_value: &'static str, pub update: &'static str,
    pub items: &'static str, pub struct_type: &'static str,
    pub funcs: &'static str, pub editable: bool,
}
/// One enum item; `icon` keeps the symbolic icon name ("" when none).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EnumItem {
    pub value: i32, pub identifier: &'static str, pub icon: &'static str,
    pub name: &'static str, pub description: &'static str,
}
pub fn property(struct_name: &str, identifier: &str) -> Option<&'static PropDef> {
    PROPERTIES.iter().find(|p| p.struct_name == struct_name && p.identifier == identifier)
}
pub fn properties_of<'a>(struct_name: &'a str) -> impl Iterator<Item = &'static PropDef> + 'a {
    PROPERTIES.iter().filter(move |p| p.struct_name == struct_name)
}
pub fn enum_by_identifier<'a>(items: &'a [EnumItem], identifier: &str) -> Option<&'a EnumItem> {
    items.iter().find(|i| i.identifier == identifier)
}
pub fn enum_by_value<'a>(items: &'a [EnumItem], value: i32) -> Option<&'a EnumItem> {
    items.iter().find(|i| i.value == value)
}
/// Escape a name the way RNA path building does for quoted keys.
pub fn escape_path_name(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    for c in name.chars() {
        if c == '\\' || c == '"' { out.push('\\'); }
        out.push(c);
    }
    out
}

pub const STRUCTS: &[StructDef] = &[
    StructDef { name: "BoneColor", base: "" },
    StructDef { name: "BoneCollectionMemberships", base: "" },
    StructDef { name: "Bone", base: "" },
    StructDef { name: "EditBone", base: "" },
    StructDef { name: "ArmatureBones", base: "" },
    StructDef { name: "ArmatureEditBones", base: "" },
    StructDef { name: "BoneCollections", base: "" },
    StructDef { name: "Armature", base: "ID" },
    StructDef { name: "BoneCollection", base: "" },
];
pub const PROPERTIES: &[PropDef] = &[
    PropDef { struct_name: "BoneColor", kind: "enum", identifier: "palette", label: "Color Set", description: "Color palette to use", sdna: "palette_index", range: "", soft_range: "", default_value: "", update: "rna_BoneColor_update", items: "rna_enum_color_palettes_items", struct_type: "", funcs: "rna_BoneColor_palette_index_set", editable: true },
    PropDef { struct_name: "BoneColor", kind: "bool", identifier: "is_custom", label: "Use Custom Color", description: "A color palette is user-defined, instead of using a theme-defined one", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "", funcs: "rna_BoneColor_is_custom_get", editable: false },
    PropDef { struct_name: "BoneColor", kind: "pointer", identifier: "custom", label: "Custom", description: "The custom bone colors, used when palette is 'CUSTOM'", sdna: "", range: "", soft_range: "", default_value: "", update: "rna_BoneColor_update", items: "", struct_type: "ThemeBoneColorSet", funcs: "", editable: true },
    PropDef { struct_name: "Bone/EditBone/PoseBone curved", kind: "float", identifier: "bbone_rollin", label: "Roll In", description: "Roll offset for the start of the B-Bone, adjusts twist", sdna: "roll1", range: "", soft_range: "-M_PI * 2, M_PI * 2", default_value: "", update: "", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "Bone/EditBone/PoseBone curved", kind: "float", identifier: "bbone_rollout", label: "Roll Out", description: "Roll offset for the end of the B-Bone, adjusts twist", sdna: "roll2", range: "", soft_range: "-M_PI * 2, M_PI * 2", default_value: "", update: "", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "Bone/EditBone/PoseBone curved", kind: "bool", identifier: "use_endroll_as_inroll", label: "Inherit End Roll", description: "Add Roll Out of the Start Handle bone to the Roll In value", sdna: "bbone_flag", range: "", soft_range: "", default_value: "", update: "rna_Armature_dependency_update", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "Bone/EditBone/PoseBone curved", kind: "float", identifier: "bbone_curveinx", label: "In X", description: "X-axis handle offset for start of the B-Bone's curve, adjusts curvature", sdna: "curve_in_x", range: "", soft_range: "-FLT_MAX, FLT_MAX", default_value: "", update: "", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "Bone/EditBone/PoseBone curved", kind: "float", identifier: "bbone_curveinz", label: "In Z", description: "Z-axis handle offset for start of the B-Bone's curve, adjusts curvature", sdna: "curve_in_z", range: "", soft_range: "-FLT_MAX, FLT_MAX", default_value: "", update: "", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "Bone/EditBone/PoseBone curved", kind: "float", identifier: "bbone_curveoutx", label: "Out X", description: "X-axis handle offset for end of the B-Bone's curve, adjusts curvature", sdna: "curve_out_x", range: "", soft_range: "-FLT_MAX, FLT_MAX", default_value: "", update: "", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "Bone/EditBone/PoseBone curved", kind: "float", identifier: "bbone_curveoutz", label: "Out Z", description: "Z-axis handle offset for end of the B-Bone's curve, adjusts curvature", sdna: "curve_out_z", range: "", soft_range: "-FLT_MAX, FLT_MAX", default_value: "", update: "", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "Bone/EditBone/PoseBone curved", kind: "float", identifier: "bbone_easein", label: "Ease In", description: "Length of first Bézier Handle (for B-Bones only)", sdna: "ease1", range: "", soft_range: "-5.0f, 5.0f", default_value: "is_posebone ? 0.0f : 1.0f", update: "", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "Bone/EditBone/PoseBone curved", kind: "float", identifier: "bbone_easeout", label: "Ease Out", description: "Length of second Bézier Handle (for B-Bones only)", sdna: "ease2", range: "", soft_range: "-5.0f, 5.0f", default_value: "is_posebone ? 0.0f : 1.0f", update: "", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "Bone/EditBone/PoseBone curved", kind: "bool", identifier: "use_scale_easing", label: "Scale Easing", description: "Multiply the final easing values by the Scale In/Out Y factors", sdna: "bbone_flag", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "Bone/EditBone/PoseBone curved", kind: "float_array", identifier: "bbone_scalein", label: "Scale In", description: "Scale factors for the start of the B-Bone, adjusts thickness (for tapering effects)", sdna: "scale_in", range: "", soft_range: "0.0f, FLT_MAX", default_value: "1.0f", update: "", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "Bone/EditBone/PoseBone curved", kind: "float_array", identifier: "bbone_scaleout", label: "Scale Out", description: "Scale factors for the end of the B-Bone, adjusts thickness (for tapering effects)", sdna: "scale_out", range: "", soft_range: "0.0f, FLT_MAX", default_value: "1.0f", update: "", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "Bone/EditBone", kind: "string", identifier: "name", label: "Name", description: "", sdna: "name", range: "", soft_range: "", default_value: "", update: "rna_Bone_update_renamed", items: "", struct_type: "", funcs: "rna_EditBone_name_set,rna_Bone_name_set", editable: true },
    PropDef { struct_name: "Bone/EditBone", kind: "pointer", identifier: "color", label: "", description: "", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "BoneColor", funcs: "", editable: false },
    PropDef { struct_name: "Bone/EditBone", kind: "enum", identifier: "display_type", label: "Display Type", description: "", sdna: "drawtype", range: "", soft_range: "", default_value: "", update: "rna_Armature_redraw_data", items: "prop_drawtype_items", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "Bone/EditBone", kind: "bool", identifier: "use_connect", label: "", description: "", sdna: "flag", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "Bone/EditBone", kind: "bool", identifier: "use_inherit_rotation", label: "Inherit Rotation", description: "Bone inherits rotation or scale from parent bone", sdna: "!flag", range: "", soft_range: "", default_value: "true", update: "rna_Armature_update_data", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "Bone/EditBone", kind: "bool", identifier: "use_envelope_multiply", label: "Multiply Vertex Group with Envelope", description: "When deforming bone, multiply effects of Vertex Group weights with Envelope influence", sdna: "flag", range: "", soft_range: "", default_value: "", update: "rna_Armature_update_data", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "Bone/EditBone", kind: "bool", identifier: "use_deform", label: "Deform", description: "Enable Bone to deform geometry", sdna: "!flag", range: "", soft_range: "", default_value: "", update: "rna_Armature_update_data", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "Bone/EditBone", kind: "enum", identifier: "inherit_scale", label: "Inherit Scale", description: "Specifies how the bone inherits scaling from the parent bone", sdna: "inherit_scale_mode", range: "", soft_range: "", default_value: "", update: "rna_Armature_update_data", items: "prop_inherit_scale_mode", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "Bone/EditBone", kind: "bool", identifier: "use_local_location", label: "Local Location", description: "Bone location is set in local space", sdna: "!flag", range: "", soft_range: "", default_value: "true", update: "rna_Armature_update_data", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "Bone/EditBone", kind: "bool", identifier: "use_relative_parent", label: "Relative Parenting", description: "Object children will use relative transform, like deform", sdna: "flag", range: "", soft_range: "", default_value: "", update: "rna_Armature_update_data", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "Bone/EditBone", kind: "bool", identifier: "show_wire", label: "Display Wire", description: "Bone is always displayed in wireframe regardless of viewport shading mode (useful for non-obstructive custom bone shapes)", sdna: "flag", range: "", soft_range: "", default_value: "", update: "rna_Armature_redraw_data", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "Bone/EditBone", kind: "bool", identifier: "use_cyclic_offset", label: "Cyclic Offset", description: "When bone does not have a parent, it receives cyclic offset effects (Deprecated)", sdna: "!flag", range: "", soft_range: "", default_value: "", update: "rna_Armature_update_data", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "Bone/EditBone", kind: "bool", identifier: "hide_select", label: "Selectable", description: "Bone is able to be selected", sdna: "flag", range: "", soft_range: "", default_value: "", update: "rna_EditBone_hide_updaterna_Bone_hide_update", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "Bone/EditBone", kind: "float", identifier: "envelope_distance", label: "Envelope Deform Distance", description: "Bone deformation distance (for Envelope deform only)", sdna: "dist", range: "0.0f, 1000.0f", soft_range: "", default_value: "", update: "rna_Armature_editbone_transform_updaterna_Armature_update_data", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "Bone/EditBone", kind: "float", identifier: "envelope_weight", label: "Envelope Deform Weight", description: "Bone deformation weight (for Envelope deform only)", sdna: "weight", range: "0.0f, 1000.0f", soft_range: "", default_value: "", update: "rna_Armature_update_data", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "Bone/EditBone", kind: "float", identifier: "head_radius", label: "Envelope Head Radius", description: "Radius of head of bone (for Envelope deform only)", sdna: "rad_head", range: "", soft_range: "0.01, 100", default_value: "", update: "rna_Armature_editbone_transform_updaterna_Armature_update_data", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "Bone/EditBone", kind: "float", identifier: "tail_radius", label: "Envelope Tail Radius", description: "Radius of tail of bone (for Envelope deform only)", sdna: "rad_tail", range: "", soft_range: "0.01, 100", default_value: "", update: "rna_Armature_editbone_transform_updaterna_Armature_update_data", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "Bone/EditBone", kind: "int", identifier: "bbone_segments", label: "B-Bone Segments", description: "Number of subdivisions of bone (for B-Bones only)", sdna: "segments", range: "1, 32", soft_range: "", default_value: "", update: "rna_Armature_editbone_transform_updaterna_Armature_dependency_update", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "Bone/EditBone", kind: "enum", identifier: "bbone_mapping_mode", label: "B-Bone Vertex Mapping Mode", description: "Selects how the vertices are mapped to B-Bone segments based on their position", sdna: "bbone_mapping_mode", range: "", soft_range: "", default_value: "", update: "rna_Armature_update_data", items: "prop_bbone_mapping_mode", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "Bone/EditBone", kind: "float", identifier: "bbone_x", label: "B-Bone Display X Width", description: "B-Bone X size", sdna: "xwidth", range: "", soft_range: "0.0f, 1000.0f", default_value: "0.1f", update: "rna_Armature_editbone_transform_updaterna_Armature_update_data", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "Bone/EditBone", kind: "float", identifier: "bbone_z", label: "B-Bone Display Z Width", description: "B-Bone Z size", sdna: "zwidth", range: "", soft_range: "0.0f, 1000.0f", default_value: "0.1f", update: "rna_Armature_editbone_transform_updaterna_Armature_update_data", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "Bone/EditBone", kind: "enum", identifier: "bbone_handle_type_start", label: "B-Bone Start Handle Type", description: "Selects how the start handle of the B-Bone is computed", sdna: "bbone_prev_type", range: "", soft_range: "", default_value: "", update: "rna_Armature_dependency_update", items: "prop_bbone_handle_type", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "Bone/EditBone", kind: "pointer", identifier: "bbone_custom_handle_start", label: "", description: "", sdna: "bbone_prev", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "EditBoneBone", funcs: "", editable: true },
    PropDef { struct_name: "Bone/EditBone", kind: "bool_array", identifier: "bbone_handle_use_scale_start", label: "Start Handle Scale", description: "Multiply B-Bone Scale In channels by the local scale values of the start handle. This is done after the Scale Easing option and isn't affected by it.", sdna: "", range: "", soft_range: "", default_value: "", update: "rna_Armature_update_data", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "Bone/EditBone", kind: "bool", identifier: "bbone_handle_use_ease_start", label: "Start Handle Ease", description: "Multiply the B-Bone Ease In channel by the local Y scale value of the start handle. This is done after the Scale Easing option and isn't affected by it.", sdna: "bbone_prev_flag", range: "", soft_range: "", default_value: "", update: "rna_Armature_update_data", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "Bone/EditBone", kind: "enum", identifier: "bbone_handle_type_end", label: "B-Bone End Handle Type", description: "Selects how the end handle of the B-Bone is computed", sdna: "bbone_next_type", range: "", soft_range: "", default_value: "", update: "rna_Armature_dependency_update", items: "prop_bbone_handle_type", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "Bone/EditBone", kind: "pointer", identifier: "bbone_custom_handle_end", label: "", description: "", sdna: "bbone_next", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "EditBoneBone", funcs: "", editable: true },
    PropDef { struct_name: "Bone/EditBone", kind: "bool_array", identifier: "bbone_handle_use_scale_end", label: "End Handle Scale", description: "Multiply B-Bone Scale Out channels by the local scale values of the end handle. This is done after the Scale Easing option and isn't affected by it.", sdna: "", range: "", soft_range: "", default_value: "", update: "rna_Armature_update_data", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "Bone/EditBone", kind: "bool", identifier: "bbone_handle_use_ease_end", label: "End Handle Ease", description: "Multiply the B-Bone Ease Out channel by the local Y scale value of the end handle. This is done after the Scale Easing option and isn't affected by it.", sdna: "bbone_next_flag", range: "", soft_range: "", default_value: "", update: "rna_Armature_update_data", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "BoneCollectionMemberships", kind: "function", identifier: "clear", label: "", description: "", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "Bone", kind: "pointer", identifier: "parent", label: "Parent", description: "Parent bone (in same Armature)", sdna: "parent", range: "", soft_range: "", default_value: "", update: "rna_Armature_redraw_data", items: "", struct_type: "Bone", funcs: "", editable: true },
    PropDef { struct_name: "Bone", kind: "collection", identifier: "children", label: "Children", description: "Bones which are children of this bone", sdna: "childbase", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "Bone", funcs: "", editable: true },
    PropDef { struct_name: "Bone", kind: "collection", identifier: "collections", label: "Collections", description: "Bone Collections that contain this bone", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "BoneCollection", funcs: "rna_Bone_collections_begin,rna_iterator_listbase_next,rna_iterator_listbase_end,rna_Bone_collections_get", editable: true },
    PropDef { struct_name: "Bone", kind: "bool", identifier: "hide", label: "Hide", description: "Bone is not visible when it is in Edit Mode", sdna: "flag", range: "", soft_range: "", default_value: "", update: "rna_Bone_hide_update", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "Bone", kind: "float_array", identifier: "matrix", label: "Bone Matrix", description: "33 bone matrix", sdna: "bone_mat", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "", funcs: "", editable: false },
    PropDef { struct_name: "Bone", kind: "float_array", identifier: "matrix_local", label: "Bone Armature-Relative Matrix", description: "44 bone matrix relative to armature", sdna: "arm_mat", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "", funcs: "", editable: false },
    PropDef { struct_name: "Bone", kind: "float_array", identifier: "tail", label: "Tail", description: "Location of tail end of the bone relative to its parent", sdna: "tail", range: "", soft_range: "-FLT_MAX, FLT_MAX", default_value: "", update: "", items: "", struct_type: "", funcs: "", editable: false },
    PropDef { struct_name: "Bone", kind: "float_array", identifier: "tail_local", label: "Armature-Relative Tail", description: "Location of tail end of the bone relative to armature", sdna: "arm_tail", range: "", soft_range: "-FLT_MAX, FLT_MAX", default_value: "", update: "", items: "", struct_type: "", funcs: "", editable: false },
    PropDef { struct_name: "Bone", kind: "float_array", identifier: "head", label: "Head", description: "Location of head end of the bone relative to its parent", sdna: "head", range: "", soft_range: "-FLT_MAX, FLT_MAX", default_value: "", update: "", items: "", struct_type: "", funcs: "", editable: false },
    PropDef { struct_name: "Bone", kind: "float_array", identifier: "head_local", label: "Armature-Relative Head", description: "Location of head end of the bone relative to armature", sdna: "arm_head", range: "", soft_range: "-FLT_MAX, FLT_MAX", default_value: "", update: "", items: "", struct_type: "", funcs: "", editable: false },
    PropDef { struct_name: "Bone", kind: "float", identifier: "length", label: "Length", description: "Length of the bone", sdna: "length", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "", funcs: "", editable: false },
    PropDef { struct_name: "EditBone", kind: "collection", identifier: "collections", label: "Collections", description: "Bone Collections that contain this bone", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "BoneCollection", funcs: "rna_EditBone_collections_begin,rna_iterator_listbase_next,rna_iterator_listbase_end,rna_Bone_collections_get", editable: false },
    PropDef { struct_name: "EditBone", kind: "pointer", identifier: "parent", label: "Parent", description: "Parent edit bone (in same Armature)", sdna: "", range: "", soft_range: "", default_value: "", update: "rna_Armature_redraw_data", items: "", struct_type: "EditBone", funcs: "rna_EditBone_parent_get,rna_EditBone_parent_set", editable: true },
    PropDef { struct_name: "EditBone", kind: "float", identifier: "roll", label: "Roll", description: "Bone rotation around head-tail axis", sdna: "roll", range: "", soft_range: "-M_PI * 2, M_PI * 2", default_value: "", update: "rna_Armature_editbone_transform_update", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "EditBone", kind: "float_array", identifier: "head", label: "Head", description: "Location of head end of the bone", sdna: "head", range: "", soft_range: "-FLT_MAX, FLT_MAX", default_value: "", update: "rna_Armature_editbone_transform_update", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "EditBone", kind: "float_array", identifier: "tail", label: "Tail", description: "Location of tail end of the bone", sdna: "tail", range: "", soft_range: "-FLT_MAX, FLT_MAX", default_value: "", update: "rna_Armature_editbone_transform_update", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "EditBone", kind: "float", identifier: "length", label: "Length", description: "Length of the bone. Changing moves the tail end.", sdna: "", range: "0, FLT_MAX", soft_range: "", default_value: "", update: "rna_Armature_editbone_transform_update", items: "", struct_type: "", funcs: "rna_EditBone_length_get,rna_EditBone_length_set", editable: true },
    PropDef { struct_name: "EditBone", kind: "bool", identifier: "hide", label: "Hide", description: "Bone is not visible when in Edit Mode", sdna: "flag", range: "", soft_range: "", default_value: "", update: "rna_EditBone_hide_update", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "EditBone", kind: "bool", identifier: "lock", label: "Lock", description: "Bone is not able to be transformed when in Edit Mode", sdna: "flag", range: "", soft_range: "", default_value: "", update: "rna_Armature_redraw_data", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "EditBone", kind: "bool", identifier: "select", label: "Select", description: "", sdna: "flag", range: "", soft_range: "", default_value: "", update: "rna_Armature_redraw_data", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "EditBone", kind: "bool", identifier: "select_head", label: "Head Select", description: "", sdna: "flag", range: "", soft_range: "", default_value: "", update: "rna_Armature_redraw_data", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "EditBone", kind: "bool", identifier: "select_tail", label: "Tail Select", description: "", sdna: "flag", range: "", soft_range: "", default_value: "", update: "rna_Armature_redraw_data", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "EditBone", kind: "float_array", identifier: "matrix", label: "Edit Bone Matrix", description: "Matrix combining location and rotation of the bone (head position, direction and roll), in armature space (does not include/support bone's length/size)", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "", funcs: "rna_EditBone_matrix_get,rna_EditBone_matrix_set", editable: true },
    PropDef { struct_name: "ArmatureBones", kind: "pointer", identifier: "active", label: "Active Bone", description: "Armature's active bone", sdna: "act_bone", range: "", soft_range: "", default_value: "", update: "rna_Armature_update", items: "", struct_type: "Bone", funcs: "rna_Armature_act_bone_set", editable: true },
    PropDef { struct_name: "ArmatureEditBones", kind: "pointer", identifier: "active", label: "Active EditBone", description: "Armatures active edit bone", sdna: "act_edbone", range: "", soft_range: "", default_value: "", update: "rna_Armature_update", items: "", struct_type: "EditBone", funcs: "rna_Armature_act_edit_bone_set", editable: true },
    PropDef { struct_name: "ArmatureEditBones", kind: "function", identifier: "new", label: "", description: "", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "ArmatureEditBones", kind: "string", identifier: "name", label: "", description: "New name for the bone", sdna: "", range: "", soft_range: "", default_value: "\"Object\"", update: "", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "ArmatureEditBones", kind: "pointer", identifier: "bone", label: "", description: "Newly created edit bone", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "EditBone", funcs: "", editable: true },
    PropDef { struct_name: "ArmatureEditBones", kind: "function", identifier: "remove", label: "", description: "", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "ArmatureEditBones", kind: "pointer", identifier: "bone", label: "", description: "EditBone to remove", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "EditBone", funcs: "", editable: true },
    PropDef { struct_name: "BoneCollections", kind: "pointer", identifier: "active", label: "Active Collection", description: "Armature's active bone collection", sdna: "runtime->active_collection", range: "", soft_range: "", default_value: "", update: "NC_OBJECT | ND_BONE_COLLECTION", items: "", struct_type: "BoneCollection", funcs: "rna_BoneCollections_active_get,rna_BoneCollections_active_set", editable: true },
    PropDef { struct_name: "BoneCollections", kind: "int", identifier: "active_index", label: "Active Collection Index", description: "", sdna: "runtime->active_collection_index", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "BoneCollections", kind: "string", identifier: "active_name", label: "Active Collection Name", description: "", sdna: "active_collection_name", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "BoneCollections", kind: "bool", identifier: "is_solo_active", label: "Solo Active", description: "Read-only flag that indicates there is at least one bone collection marked as 'solo'", sdna: "flag", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "", funcs: "", editable: false },
    PropDef { struct_name: "BoneCollections", kind: "function", identifier: "new", label: "", description: "", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "BoneCollections", kind: "string", identifier: "name", label: "Name", description: "Name of the new collection. Blender will ensure it is unique within the collections of the Armature.", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "BoneCollections", kind: "pointer", identifier: "parent", label: "Parent Collection", description: "If not None, the new bone collection becomes a child of this collection", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "BoneCollection", funcs: "", editable: true },
    PropDef { struct_name: "BoneCollections", kind: "pointer", identifier: "bonecollection", label: "", description: "Newly created bone collection", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "BoneCollection", funcs: "", editable: true },
    PropDef { struct_name: "BoneCollections", kind: "function", identifier: "remove", label: "", description: "", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "BoneCollections", kind: "pointer", identifier: "bone_collection", label: "Bone Collection", description: "The bone collection to remove", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "BoneCollection", funcs: "", editable: true },
    PropDef { struct_name: "BoneCollections", kind: "function", identifier: "move", label: "", description: "", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "BoneCollections", kind: "int", identifier: "from_index", label: "From Index", description: "Index to move", sdna: "", range: "INT_MIN, INT_MAX", soft_range: "0, 10000", default_value: "-1", update: "", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "BoneCollections", kind: "int", identifier: "to_index", label: "To Index", description: "Target index", sdna: "", range: "INT_MIN, INT_MAX", soft_range: "0, 10000", default_value: "-1", update: "", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "Armature", kind: "function", identifier: "transform", label: "", description: "", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "Armature", kind: "float_array", identifier: "matrix", label: "", description: "Matrix", sdna: "", range: "", soft_range: "0.0f, 0.0f", default_value: "", update: "", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "Armature", kind: "collection", identifier: "bones", label: "Bones", description: "", sdna: "bonebase", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "Bone", funcs: "rna_Armature_bones_next,rna_Armature_bones_lookup_string", editable: true },
    PropDef { struct_name: "Armature", kind: "collection", identifier: "edit_bones", label: "Edit Bones", description: "", sdna: "edbo", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "EditBone", funcs: "", editable: true },
    PropDef { struct_name: "Armature", kind: "collection", identifier: "collections", label: "Bone Collections (Roots)", description: "", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "BoneCollection", funcs: "rna_iterator_bone_collections_roots_begin,rna_iterator_array_next,rna_iterator_array_end,rna_iterator_array_dereference_get,rna_iterator_bone_collections_roots_length", editable: true },
    PropDef { struct_name: "Armature", kind: "collection", identifier: "collections_all", label: "Bone Collections (All)", description: "List of all bone collections of the armature", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "BoneCollection", funcs: "rna_iterator_bone_collections_all_begin,rna_iterator_array_next,rna_iterator_array_end,rna_iterator_array_dereference_get,rna_iterator_bone_collections_all_length", editable: false },
    PropDef { struct_name: "Armature", kind: "enum", identifier: "pose_position", label: "Pose Position", description: "Show armature in binding pose or final posed state", sdna: "", range: "", soft_range: "", default_value: "", update: "rna_Armature_update_data", items: "prop_pose_position_items", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "Armature", kind: "enum", identifier: "display_type", label: "Display Type", description: "", sdna: "drawtype", range: "", soft_range: "", default_value: "", update: "rna_Armature_redraw_data", items: "prop_drawtype_items", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "Armature", kind: "bool", identifier: "show_axes", label: "Display Axes", description: "Display bone axes", sdna: "flag", range: "", soft_range: "", default_value: "", update: "rna_Armature_redraw_data", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "Armature", kind: "float", identifier: "axes_position", label: "Axes Position", description: "", sdna: "axes_position", range: "0.0, 1.0", soft_range: "", default_value: "", update: "", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "Armature", kind: "enum", identifier: "relation_line_position", label: "Relation Line Position", description: "The start position of the relation lines from parent to child bones", sdna: "", range: "", soft_range: "", default_value: "", update: "rna_Armature_redraw_data", items: "prop_relation_lines_items", struct_type: "", funcs: "rna_Armature_relation_line_position_get,rna_Armature_relation_line_position_set", editable: true },
    PropDef { struct_name: "Armature", kind: "bool", identifier: "show_names", label: "Display Names", description: "Display bone names", sdna: "flag", range: "", soft_range: "", default_value: "", update: "rna_Armature_redraw_data", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "Armature", kind: "bool", identifier: "use_mirror_x", label: "X-Axis Mirror", description: "Apply changes to matching bone on opposite side of X-Axis", sdna: "flag", range: "", soft_range: "", default_value: "", update: "rna_Armature_redraw_data", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "Armature", kind: "bool", identifier: "show_bone_custom_shapes", label: "Display Custom Bone Shapes", description: "Display bones with their custom shapes", sdna: "!flag", range: "", soft_range: "", default_value: "", update: "rna_Armature_redraw_data", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "Armature", kind: "bool", identifier: "show_bone_colors", label: "Display Bone Colors", description: "Display bone colors", sdna: "flag", range: "", soft_range: "", default_value: "", update: "rna_Armature_redraw_data", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "Armature", kind: "bool", identifier: "is_editmode", label: "Is Editmode", description: "True when used in editmode", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "", funcs: "rna_Armature_is_editmode_get", editable: false },
    PropDef { struct_name: "BoneCollection", kind: "string", identifier: "name", label: "Name", description: "Unique within the Armature", sdna: "name", range: "", soft_range: "", default_value: "", update: "NC_OBJECT | ND_BONE_COLLECTION", items: "", struct_type: "", funcs: "rna_BoneCollection_name_set", editable: true },
    PropDef { struct_name: "BoneCollection", kind: "bool", identifier: "is_expanded", label: "Expanded", description: "This bone collection is expanded in the bone collections tree view", sdna: "flags", range: "", soft_range: "", default_value: "", update: "NC_OBJECT | ND_BONE_COLLECTION", items: "", struct_type: "", funcs: "rna_BoneCollection_is_expanded_set", editable: true },
    PropDef { struct_name: "BoneCollection", kind: "bool", identifier: "is_visible", label: "Visible", description: "Bones in this collection will be visible in pose/object mode", sdna: "flags", range: "", soft_range: "", default_value: "true", update: "NC_OBJECT | ND_BONE_COLLECTION", items: "", struct_type: "", funcs: "rna_BoneCollection_is_visible_set", editable: true },
    PropDef { struct_name: "BoneCollection", kind: "bool", identifier: "is_visible_ancestors", label: "Ancestors Effectively Visible", description: "", sdna: "flags", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "", funcs: "", editable: true },
    PropDef { struct_name: "BoneCollection", kind: "bool", identifier: "is_visible_effectively", label: "Effective Visibility", description: "Whether this bone collection is effectively visible in the viewport. This is True when this bone collection and all of its ancestors are visible, or when it is marked as 'solo'.", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "", funcs: "rna_BoneCollection_is_visible_effectively_get", editable: false },
    PropDef { struct_name: "BoneCollection", kind: "bool", identifier: "is_solo", label: "Solo", description: "Show only this bone collection, and others also marked as 'solo'", sdna: "flags", range: "", soft_range: "", default_value: "", update: "NC_OBJECT | ND_BONE_COLLECTION", items: "", struct_type: "", funcs: "rna_BoneCollection_is_solo_set", editable: true },
    PropDef { struct_name: "BoneCollection", kind: "bool", identifier: "is_local_override", label: "Is Local Override", description: "This collection was added via a library override in the current blend file", sdna: "flags", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "", funcs: "", editable: false },
    PropDef { struct_name: "BoneCollection", kind: "bool", identifier: "is_editable", label: "Is Editable", description: "This collection is owned by a local Armature, or was added via a library override in the current blend file", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "", funcs: "rna_BoneCollection_is_editable_get", editable: false },
    PropDef { struct_name: "BoneCollection", kind: "collection", identifier: "bones", label: "Bones", description: "Bones assigned to this bone collection. In armature edit mode this will always return an empty list of bones, as the bone collection memberships are only synchronized when exiting edit mode.", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "Bone", funcs: "rna_BoneCollection_bones_begin,rna_iterator_listbase_next,rna_iterator_listbase_end,rna_BoneCollection_bones_get", editable: false },
    PropDef { struct_name: "BoneCollection", kind: "collection", identifier: "children", label: "", description: "", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "BoneCollection", funcs: "rna_iterator_bone_collection_children_begin,rna_iterator_array_next,rna_iterator_array_end,rna_iterator_array_dereference_get,rna_iterator_bone_collection_children_length", editable: false },
    PropDef { struct_name: "BoneCollection", kind: "pointer", identifier: "parent", label: "Parent", description: "Parent bone collection. Note that accessing this requires a scan of all the bone collections to find the parent.", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "BoneCollection", funcs: "rna_BoneCollection_parent_get,rna_BoneCollection_parent_set", editable: true },
    PropDef { struct_name: "BoneCollection", kind: "int", identifier: "index", label: "Index", description: "Index of this bone collection in the armature.collections_all array. Note that finding this index requires a scan of all the bone collections, so do access this with care.", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "", funcs: "rna_BoneCollection_index_get", editable: false },
    PropDef { struct_name: "BoneCollection", kind: "int", identifier: "child_number", label: "Child Number", description: "Index of this collection into its parent's list of children. Note that finding this index requires a scan of all the bone collections, so do access this with care.", sdna: "", range: "", soft_range: "", default_value: "", update: "", items: "", struct_type: "", funcs: "rna_BoneCollection_child_number_get,rna_BoneCollection_child_number_set", editable: true },
];


pub const ARM_RESTPOS: i32 = 1 << 0;
pub const ARM_DRAWAXES: i32 = 1 << 2;
pub const ARM_DRAWNAMES: i32 = 1 << 3;
pub const ARM_DRAW_RELATION_FROM_HEAD: i32 = 1 << 5;
pub const ARM_BCOLL_SOLO_ACTIVE: i32 = 1 << 6;
pub const ARM_MIRROR_EDIT: i32 = 1 << 8;
pub const ARM_NO_CUSTOM: i32 = 1 << 10;
pub const ARM_COL_CUSTOM: i32 = 1 << 11;
pub const BONE_SELECTED: i32 = 1 << 0;
pub const BONE_ROOTSEL: i32 = 1 << 1;
pub const BONE_TIPSEL: i32 = 1 << 2;
pub const BONE_CONNECTED: i32 = 1 << 4;
pub const BONE_HINGE: i32 = 1 << 9;
pub const BONE_HIDDEN_A: i32 = 1 << 10;
pub const BONE_MULT_VG_ENV: i32 = 1 << 11;
pub const BONE_NO_DEFORM: i32 = 1 << 12;
pub const BONE_DRAWWIRE: i32 = 1 << 17;
pub const BONE_NO_CYCLICOFFSET: i32 = 1 << 18;
pub const BONE_EDITMODE_LOCKED: i32 = 1 << 19;
pub const BONE_UNSELECTABLE: i32 = 1 << 21;
pub const BONE_NO_LOCAL_LOCATION: i32 = 1 << 22;
pub const BONE_RELATIVE_PARENTING: i32 = 1 << 23;
pub const BBONE_ADD_PARENT_END_ROLL: i32 = 1 << 0;
pub const BBONE_SCALE_EASING: i32 = 1 << 1;
pub const BBONE_HANDLE_SCALE_X: i32 = 1 << 0;
pub const BBONE_HANDLE_SCALE_Y: i32 = 1 << 1;
pub const BBONE_HANDLE_SCALE_Z: i32 = 1 << 2;
pub const BBONE_HANDLE_SCALE_EASE: i32 = 1 << 3;
pub const BONE_COLLECTION_VISIBLE: i32 = 1 << 0;
pub const BONE_COLLECTION_OVERRIDE_LIBRARY_LOCAL: i32 = 1 << 2;
pub const BONE_COLLECTION_ANCESTORS_VISIBLE: i32 = 1 << 3;
pub const BONE_COLLECTION_SOLO: i32 = 1 << 4;
pub const BONE_COLLECTION_EXPANDED: i32 = 1 << 5;
pub const COLOR_SETS_MAX_THEMED_INDEX: i32 = 20;

pub const RNA_ENUM_COLOR_PALETTES_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, identifier: "DEFAULT", icon: "", name: "Default Colors", description: "" },
    EnumItem { value: 1, identifier: "THEME01", icon: "ICON_COLORSET_01_VEC", name: "01 - Theme Color Set", description: "" },
    EnumItem { value: 2, identifier: "THEME02", icon: "ICON_COLORSET_02_VEC", name: "02 - Theme Color Set", description: "" },
    EnumItem { value: 3, identifier: "THEME03", icon: "ICON_COLORSET_03_VEC", name: "03 - Theme Color Set", description: "" },
    EnumItem { value: 4, identifier: "THEME04", icon: "ICON_COLORSET_04_VEC", name: "04 - Theme Color Set", description: "" },
    EnumItem { value: 5, identifier: "THEME05", icon: "ICON_COLORSET_05_VEC", name: "05 - Theme Color Set", description: "" },
    EnumItem { value: 6, identifier: "THEME06", icon: "ICON_COLORSET_06_VEC", name: "06 - Theme Color Set", description: "" },
    EnumItem { value: 7, identifier: "THEME07", icon: "ICON_COLORSET_07_VEC", name: "07 - Theme Color Set", description: "" },
    EnumItem { value: 8, identifier: "THEME08", icon: "ICON_COLORSET_08_VEC", name: "08 - Theme Color Set", description: "" },
    EnumItem { value: 9, identifier: "THEME09", icon: "ICON_COLORSET_09_VEC", name: "09 - Theme Color Set", description: "" },
    EnumItem { value: 10, identifier: "THEME10", icon: "ICON_COLORSET_10_VEC", name: "10 - Theme Color Set", description: "" },
    EnumItem { value: 11, identifier: "THEME11", icon: "ICON_COLORSET_11_VEC", name: "11 - Theme Color Set", description: "" },
    EnumItem { value: 12, identifier: "THEME12", icon: "ICON_COLORSET_12_VEC", name: "12 - Theme Color Set", description: "" },
    EnumItem { value: 13, identifier: "THEME13", icon: "ICON_COLORSET_13_VEC", name: "13 - Theme Color Set", description: "" },
    EnumItem { value: 14, identifier: "THEME14", icon: "ICON_COLORSET_14_VEC", name: "14 - Theme Color Set", description: "" },
    EnumItem { value: 15, identifier: "THEME15", icon: "ICON_COLORSET_15_VEC", name: "15 - Theme Color Set", description: "" },
    EnumItem { value: 16, identifier: "THEME16", icon: "ICON_COLORSET_16_VEC", name: "16 - Theme Color Set", description: "" },
    EnumItem { value: 17, identifier: "THEME17", icon: "ICON_COLORSET_17_VEC", name: "17 - Theme Color Set", description: "" },
    EnumItem { value: 18, identifier: "THEME18", icon: "ICON_COLORSET_18_VEC", name: "18 - Theme Color Set", description: "" },
    EnumItem { value: 19, identifier: "THEME19", icon: "ICON_COLORSET_19_VEC", name: "19 - Theme Color Set", description: "" },
    EnumItem { value: 20, identifier: "THEME20", icon: "ICON_COLORSET_20_VEC", name: "20 - Theme Color Set", description: "" },
    EnumItem { value: -1, identifier: "CUSTOM", icon: "", name: "Custom Color Set", description: "" },
];
pub const BBONE_HANDLE_TYPE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, identifier: "AUTO", icon: "", name: "Automatic", description: "Use connected parent and children to compute the handle" },
    EnumItem { value: 1, identifier: "ABSOLUTE", icon: "", name: "Absolute", description: "Use the position of the specified bone to compute the handle" },
    EnumItem { value: 2, identifier: "RELATIVE", icon: "", name: "Relative", description: "Use the offset of the specified bone from rest pose to compute the handle" },
    EnumItem { value: 3, identifier: "TANGENT", icon: "", name: "Tangent", description: "Use the orientation of the specified bone to compute the handle, ignoring the location" },
];
pub const BBONE_MAPPING_MODE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, identifier: "STRAIGHT", icon: "", name: "Straight", description: "Fast mapping that is good for most situations, but ignores the rest pose curvature of the B-Bone" },
    EnumItem { value: 1, identifier: "CURVED", icon: "", name: "Curved", description: "Slower mapping that gives better deformation for B-Bones that are sharply curved in rest pose" },
];
pub const INHERIT_SCALE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, identifier: "FULL", icon: "", name: "Full", description: "Inherit all effects of parent scaling" },
    EnumItem { value: 1, identifier: "FIX_SHEAR", icon: "", name: "Fix Shear", description: "Inherit scaling, but remove shearing of the child in the rest orientation" },
    EnumItem { value: 5, identifier: "ALIGNED", icon: "", name: "Aligned", description: "Rotate non-uniform parent scaling to align with the child, applying parent X scale to child X axis, and so forth" },
    EnumItem { value: 2, identifier: "AVERAGE", icon: "", name: "Average", description: "Inherit uniform scaling representing the overall change in the volume of the parent" },
    EnumItem { value: 3, identifier: "NONE", icon: "", name: "None", description: "Completely ignore parent scaling" },
    EnumItem { value: 4, identifier: "NONE_LEGACY", icon: "", name: "None (Legacy)", description: "Ignore parent scaling without compensating for parent shear. Replicates the effect of disabling the original Inherit Scale checkbox." },
];
pub const DRAW_TYPE_ITEMS: &[EnumItem] = &[
    EnumItem { value: -1, identifier: "ARMATURE_DEFINED", icon: "", name: "Armature Defined", description: "Use display mode from armature (default)" },
    EnumItem { value: 0, identifier: "OCTAHEDRAL", icon: "", name: "Octahedral", description: "Display bones as octahedral shape" },
    EnumItem { value: 1, identifier: "STICK", icon: "", name: "Stick", description: "Display bones as simple 2D lines with dots" },
    EnumItem { value: 2, identifier: "BBONE", icon: "", name: "B-Bone", description: "Display bones as boxes, showing subdivision and B-Splines" },
    EnumItem { value: 3, identifier: "ENVELOPE", icon: "", name: "Envelope", description: "Display bones as extruded spheres, showing deformation influence volume" },
    EnumItem { value: 4, identifier: "WIRE", icon: "", name: "Wire", description: "Display bones as thin wires, showing subdivision and B-Splines" },
];
/// Armature-level display types exclude the bone-only ARMATURE_DEFINED item
/// in effect (same table is registered; value -1 is not a valid armature type).
pub const POSE_POSITION_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, identifier: "POSE", icon: "", name: "Pose Position", description: "Show armature in posed state" },
    EnumItem { value: ARM_RESTPOS, identifier: "REST", icon: "", name: "Rest Position", description: "Show Armature in binding pose state (no posing possible)" },
];
pub const RELATION_LINE_ITEMS: &[EnumItem] = &[
    EnumItem { value: 0, identifier: "TAIL", icon: "", name: "Tail", description: "Draw the relationship line from the parent tail to the child head" },
    EnumItem { value: 1, identifier: "HEAD", icon: "", name: "Head", description: "Draw the relationship line from the parent head to the child head" },
];

fn set_flag(flags: &mut i32, bit: i32, v: bool) {
    if v { *flags |= bit; } else { *flags &= !bit; }
}
/// Update-callback effects, returned instead of touching depsgraph/notifiers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArmatureUpdate { SyncToEval, Data, Dependency, Redraw, Renamed, BoneSelect }

#[derive(Clone, Debug, PartialEq)]
pub struct BoneColor {
    pub palette_index: i32,
    /// Custom theme color set payload (normal/special colors), stand-in.
    pub custom: [[f32; 3]; 3],
}
impl Default for BoneColor {
    fn default() -> Self { Self { palette_index: 0, custom: [[0.0; 3]; 3] } }
}
impl BoneColor {
    pub fn set_palette_index(&mut self, value: i32) -> Result<ArmatureUpdate, String> {
        if value < -1 || value > COLOR_SETS_MAX_THEMED_INDEX {
            return Err(format!("Invalid color palette index: {}", value));
        }
        self.palette_index = value;
        Ok(ArmatureUpdate::SyncToEval)
    }
    pub fn is_custom(&self) -> bool { self.palette_index < 0 }
}

/// Fields shared by Bone and EditBone (the common/curved property sets).
#[derive(Clone, Debug, PartialEq)]
pub struct BoneCommon {
    pub name: String,
    pub color: BoneColor,
    pub drawtype: i32,
    pub flag: i32,
    pub inherit_scale_mode: i32,
    pub dist: f32, pub weight: f32, pub rad_head: f32, pub rad_tail: f32,
    pub segments: i32, pub bbone_mapping_mode: i32, pub xwidth: f32, pub zwidth: f32,
    pub bbone_prev_type: i32, pub bbone_next_type: i32,
    pub bbone_prev_flag: i32, pub bbone_next_flag: i32,
    pub roll1: f32, pub roll2: f32, pub bbone_flag: i32,
    pub curve_in_x: f32, pub curve_in_z: f32, pub curve_out_x: f32, pub curve_out_z: f32,
    pub ease1: f32, pub ease2: f32,
    pub scale_in: [f32; 3], pub scale_out: [f32; 3],
    pub collections: Vec<usize>,
}
impl Default for BoneCommon {
    fn default() -> Self {
        Self { name: String::new(), color: BoneColor::default(), drawtype: -1, flag: 0,
            inherit_scale_mode: 0, dist: 0.0, weight: 0.0, rad_head: 0.0, rad_tail: 0.0,
            segments: 1, bbone_mapping_mode: 0, xwidth: 0.1, zwidth: 0.1,
            bbone_prev_type: 0, bbone_next_type: 0, bbone_prev_flag: 0, bbone_next_flag: 0,
            roll1: 0.0, roll2: 0.0, bbone_flag: 0, curve_in_x: 0.0, curve_in_z: 0.0,
            curve_out_x: 0.0, curve_out_z: 0.0, ease1: 1.0, ease2: 1.0,
            scale_in: [1.0; 3], scale_out: [1.0; 3], collections: Vec::new() }
    }
}
impl BoneCommon {
    pub fn use_connect(&self) -> bool { self.flag & BONE_CONNECTED != 0 }
    pub fn use_inherit_rotation(&self) -> bool { self.flag & BONE_HINGE == 0 }
    pub fn set_use_inherit_rotation(&mut self, v: bool) { set_flag(&mut self.flag, BONE_HINGE, !v); }
    pub fn use_envelope_multiply(&self) -> bool { self.flag & BONE_MULT_VG_ENV != 0 }
    pub fn set_use_envelope_multiply(&mut self, v: bool) { set_flag(&mut self.flag, BONE_MULT_VG_ENV, v); }
    pub fn use_deform(&self) -> bool { self.flag & BONE_NO_DEFORM == 0 }
    pub fn set_use_deform(&mut self, v: bool) { set_flag(&mut self.flag, BONE_NO_DEFORM, !v); }
    pub fn use_local_location(&self) -> bool { self.flag & BONE_NO_LOCAL_LOCATION == 0 }
    pub fn set_use_local_location(&mut self, v: bool) { set_flag(&mut self.flag, BONE_NO_LOCAL_LOCATION, !v); }
    pub fn use_relative_parent(&self) -> bool { self.flag & BONE_RELATIVE_PARENTING != 0 }
    pub fn set_use_relative_parent(&mut self, v: bool) { set_flag(&mut self.flag, BONE_RELATIVE_PARENTING, v); }
    pub fn show_wire(&self) -> bool { self.flag & BONE_DRAWWIRE != 0 }
    pub fn set_show_wire(&mut self, v: bool) { set_flag(&mut self.flag, BONE_DRAWWIRE, v); }
    pub fn use_cyclic_offset(&self) -> bool { self.flag & BONE_NO_CYCLICOFFSET == 0 }
    pub fn set_use_cyclic_offset(&mut self, v: bool) { set_flag(&mut self.flag, BONE_NO_CYCLICOFFSET, !v); }
    /// `hide_select` is stored as the unselectable flag.
    pub fn hide_select(&self) -> bool { self.flag & BONE_UNSELECTABLE != 0 }
    pub fn set_hide_select(&mut self, v: bool) { set_flag(&mut self.flag, BONE_UNSELECTABLE, v); }
    pub fn hide(&self) -> bool { self.flag & BONE_HIDDEN_A != 0 }
    pub fn set_hide(&mut self, v: bool) { set_flag(&mut self.flag, BONE_HIDDEN_A, v); }
    /// Hiding or making unselectable clears selection flags.
    pub fn hide_update(&mut self) {
        if self.flag & (BONE_HIDDEN_A | BONE_UNSELECTABLE) != 0 {
            self.flag &= !(BONE_SELECTED | BONE_TIPSEL | BONE_ROOTSEL);
        }
    }
    pub fn use_endroll_as_inroll(&self) -> bool { self.bbone_flag & BBONE_ADD_PARENT_END_ROLL != 0 }
    pub fn set_use_endroll_as_inroll(&mut self, v: bool) { set_flag(&mut self.bbone_flag, BBONE_ADD_PARENT_END_ROLL, v); }
    pub fn use_scale_easing(&self) -> bool { self.bbone_flag & BBONE_SCALE_EASING != 0 }
    pub fn set_use_scale_easing(&mut self, v: bool) { set_flag(&mut self.bbone_flag, BBONE_SCALE_EASING, v); }
    pub fn bbone_handle_use_scale_start(&self) -> [bool; 3] {
        [self.bbone_prev_flag & BBONE_HANDLE_SCALE_X != 0,
         self.bbone_prev_flag & BBONE_HANDLE_SCALE_Y != 0,
         self.bbone_prev_flag & BBONE_HANDLE_SCALE_Z != 0]
    }
    pub fn set_bbone_handle_use_scale_start(&mut self, v: [bool; 3]) {
        for (i, bit) in [BBONE_HANDLE_SCALE_X, BBONE_HANDLE_SCALE_Y, BBONE_HANDLE_SCALE_Z].iter().enumerate() {
            set_flag(&mut self.bbone_prev_flag, *bit, v[i]);
        }
    }
    pub fn set_segments(&mut self, v: i32) { self.segments = v.clamp(1, 32); }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Bone {
    pub common: BoneCommon,
    pub parent: Option<usize>,
    pub children: Vec<usize>,
    pub head: [f32; 3], pub tail: [f32; 3],
    pub arm_head: [f32; 3], pub arm_tail: [f32; 3],
    pub bone_mat: [f32; 9], pub arm_mat: [f32; 16],
    pub length: f32,
    pub bbone_prev: Option<usize>, pub bbone_next: Option<usize>,
}
impl Bone {
    pub fn path(&self, owner_is_object: bool) -> String {
        if owner_is_object {
            format!("pose.bones[\"{}\"].bone", escape_path_name(&self.common.name))
        } else {
            format!("bones[\"{}\"]", escape_path_name(&self.common.name))
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct EditBone {
    pub common: BoneCommon,
    pub parent: Option<usize>,
    pub head: [f32; 3], pub tail: [f32; 3], pub roll: f32,
    pub bbone_prev: Option<usize>, pub bbone_next: Option<usize>,
}
impl EditBone {
    pub fn path(&self) -> String {
        format!("edit_bones[\"{}\"]", escape_path_name(&self.common.name))
    }
    pub fn length(&self) -> f32 {
        let d = [self.tail[0] - self.head[0], self.tail[1] - self.head[1], self.tail[2] - self.head[2]];
        (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt()
    }
    pub fn set_length(&mut self, length: f32) {
        let mut d = [self.tail[0] - self.head[0], self.tail[1] - self.head[1], self.tail[2] - self.head[2]];
        let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
        if len == 0.0 { d = [0.0, 0.0, 1.0]; } else { d = [d[0] / len, d[1] / len, d[2] / len]; }
        self.tail = [self.head[0] + d[0] * length, self.head[1] + d[1] * length, self.head[2] + d[2] * length];
    }
    pub fn select(&self) -> bool { self.common.flag & BONE_SELECTED != 0 }
    pub fn set_select(&mut self, v: bool) { set_flag(&mut self.common.flag, BONE_SELECTED, v); }
    pub fn select_head(&self) -> bool { self.common.flag & BONE_ROOTSEL != 0 }
    pub fn set_select_head(&mut self, v: bool) { set_flag(&mut self.common.flag, BONE_ROOTSEL, v); }
    pub fn select_tail(&self) -> bool { self.common.flag & BONE_TIPSEL != 0 }
    pub fn set_select_tail(&mut self, v: bool) { set_flag(&mut self.common.flag, BONE_TIPSEL, v); }
    pub fn lock(&self) -> bool { self.common.flag & BONE_EDITMODE_LOCKED != 0 }
    pub fn set_lock(&mut self, v: bool) { set_flag(&mut self.common.flag, BONE_EDITMODE_LOCKED, v); }
}

#[derive(Clone, Debug, PartialEq)]
pub struct BoneCollection {
    pub name: String,
    pub flags: i32,
    pub parent: Option<usize>,
    pub bones: Vec<usize>,
}
impl Default for BoneCollection {
    fn default() -> Self {
        Self { name: String::new(), flags: BONE_COLLECTION_VISIBLE | BONE_COLLECTION_ANCESTORS_VISIBLE,
               parent: None, bones: Vec::new() }
    }
}
impl BoneCollection {
    pub fn path(&self) -> String {
        format!("collections_all[\"{}\"]", escape_path_name(&self.name))
    }
    pub fn is_visible(&self) -> bool { self.flags & BONE_COLLECTION_VISIBLE != 0 }
    pub fn is_solo(&self) -> bool { self.flags & BONE_COLLECTION_SOLO != 0 }
    pub fn is_expanded(&self) -> bool { self.flags & BONE_COLLECTION_EXPANDED != 0 }
    pub fn is_local_override(&self) -> bool {
        self.flags & BONE_COLLECTION_OVERRIDE_LIBRARY_LOCAL != 0
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Armature {
    pub name: String,
    pub flag: i32,
    pub drawtype: i32,
    pub axes_position: f32,
    pub bones: Vec<Bone>,
    /// Some while in edit mode.
    pub edit_bones: Option<Vec<EditBone>>,
    pub collections: Vec<BoneCollection>,
    pub active_bone: Option<usize>,
    pub active_edit_bone: Option<usize>,
    pub active_collection: Option<usize>,
    pub active_collection_index: i32,
    pub active_collection_name: String,
    pub linked: bool,
}
impl Armature {
    pub fn is_editmode(&self) -> bool { self.edit_bones.is_some() }
    pub fn pose_position(&self) -> i32 { self.flag & ARM_RESTPOS }
    pub fn set_pose_position(&mut self, v: i32) { set_flag(&mut self.flag, ARM_RESTPOS, v == ARM_RESTPOS); }
    pub fn show_axes(&self) -> bool { self.flag & ARM_DRAWAXES != 0 }
    pub fn set_show_axes(&mut self, v: bool) { set_flag(&mut self.flag, ARM_DRAWAXES, v); }
    pub fn show_names(&self) -> bool { self.flag & ARM_DRAWNAMES != 0 }
    pub fn set_show_names(&mut self, v: bool) { set_flag(&mut self.flag, ARM_DRAWNAMES, v); }
    pub fn use_mirror_x(&self) -> bool { self.flag & ARM_MIRROR_EDIT != 0 }
    pub fn set_use_mirror_x(&mut self, v: bool) { set_flag(&mut self.flag, ARM_MIRROR_EDIT, v); }
    pub fn show_bone_custom_shapes(&self) -> bool { self.flag & ARM_NO_CUSTOM == 0 }
    pub fn set_show_bone_custom_shapes(&mut self, v: bool) { set_flag(&mut self.flag, ARM_NO_CUSTOM, !v); }
    pub fn show_bone_colors(&self) -> bool { self.flag & ARM_COL_CUSTOM != 0 }
    pub fn set_show_bone_colors(&mut self, v: bool) { set_flag(&mut self.flag, ARM_COL_CUSTOM, v); }
    pub fn relation_line_position(&self) -> i32 {
        if self.flag & ARM_DRAW_RELATION_FROM_HEAD != 0 { 1 } else { 0 }
    }
    pub fn set_relation_line_position(&mut self, v: i32) {
        match v {
            0 => self.flag &= !ARM_DRAW_RELATION_FROM_HEAD,
            1 => self.flag |= ARM_DRAW_RELATION_FROM_HEAD,
            _ => {}
        }
    }
    pub fn set_active_bone(&mut self, index: Option<usize>, from_this_armature: bool)
        -> Result<(), String> {
        match index {
            None => { self.active_bone = None; Ok(()) }
            Some(i) => {
                if !from_this_armature {
                    return Err("armature set active bone - new active does not come from this armature".to_owned());
                }
                self.active_bone = Some(i);
                if let Some(b) = self.bones.get_mut(i) {
                    b.common.flag |= BONE_SELECTED;
                }
                Ok(())
            }
        }
    }
    pub fn set_active_edit_bone(&mut self, index: Option<usize>, from_this_armature: bool) {
        match index {
            None => self.active_edit_bone = None,
            Some(i) if from_this_armature => {
                self.active_edit_bone = Some(i);
                if let Some(eb) = self.edit_bones.as_mut().and_then(|v| v.get_mut(i)) {
                    eb.common.flag |= BONE_SELECTED;
                }
            }
            _ => {}
        }
    }
    pub fn edit_bone_new(&mut self, name: &str) -> Result<usize, String> {
        match &mut self.edit_bones {
            None => Err(format!("Armature '{}' not in edit mode, cannot add an editbone", self.name)),
            Some(ebs) => {
                let mut eb = EditBone::default();
                eb.common.name = unique_name(name, ebs.iter().map(|e| e.common.name.as_str()));
                eb.tail = [0.0, 1.0, 0.0];
                ebs.push(eb);
                Ok(ebs.len() - 1)
            }
        }
    }
    pub fn edit_bone_remove(&mut self, index: usize) -> Result<EditBone, String> {
        match &mut self.edit_bones {
            None => Err(format!("Armature '{}' not in edit mode, cannot remove an editbone", self.name)),
            Some(ebs) => {
                if index >= ebs.len() {
                    return Err(format!("Armature '{}' does not contain bone at index {}", self.name, index));
                }
                Ok(ebs.remove(index))
            }
        }
    }
    /// Depth-first bone order (children before siblings), as the iterator does.
    pub fn bones_depth_first(&self) -> Vec<usize> {
        fn walk(arm: &Armature, idx: usize, out: &mut Vec<usize>) {
            out.push(idx);
            for &c in &arm.bones[idx].children { walk(arm, c, out); }
        }
        let mut out = Vec::new();
        for (i, b) in self.bones.iter().enumerate() {
            if b.parent.is_none() { walk(self, i, &mut out); }
        }
        out
    }
    pub fn find_bone(&self, name: &str) -> Option<usize> {
        self.bones.iter().position(|b| b.common.name == name)
    }
    /// Connected-parent/children sync after an edit-bone transform change.
    pub fn editbone_transform_update(&mut self, index: usize) {
        let ebs = match &mut self.edit_bones { Some(v) => v, None => return };
        if index >= ebs.len() { return; }
        let (head, tail, rad_head, rad_tail, parent, connected) = {
            let eb = &ebs[index];
            (eb.head, eb.tail, eb.common.rad_head, eb.common.rad_tail,
             eb.parent, eb.common.use_connect())
        };
        if connected {
            if let Some(p) = parent {
                if let Some(pb) = ebs.get_mut(p) {
                    pb.tail = head;
                    pb.common.rad_tail = rad_head;
                }
            }
        }
        for child in ebs.iter_mut() {
            if child.parent == Some(index) && child.common.use_connect() {
                child.head = tail;
                child.common.rad_head = rad_tail;
            }
        }
    }
    pub fn set_edit_bone_connected(&mut self, index: usize, value: bool) {
        let ebs = match &mut self.edit_bones { Some(v) => v, None => return };
        if index >= ebs.len() { return; }
        set_flag(&mut ebs[index].common.flag, BONE_CONNECTED, value);
        // Connected check: snap head to parent tail / sync tip selection.
        let parent = ebs[index].parent;
        if let Some(p) = parent {
            if value {
                let ptail = ebs[p].tail;
                let rootsel = ebs[index].common.flag & BONE_ROOTSEL != 0;
                ebs[index].head = ptail;
                if rootsel { ebs[p].common.flag |= BONE_TIPSEL; }
            } else if ebs[p].common.flag & BONE_ROOTSEL == 0 {
                ebs[p].common.flag &= !BONE_TIPSEL;
            }
        }
    }
    pub fn set_edit_bone_parent(&mut self, index: usize, parent: Option<usize>,
                                from_this_armature: bool) {
        let ebs = match &mut self.edit_bones { Some(v) => v, None => return };
        if index >= ebs.len() { return; }
        match parent {
            None => {
                if let Some(p) = ebs[index].parent {
                    if ebs[p].common.flag & BONE_ROOTSEL == 0 {
                        ebs[p].common.flag &= !BONE_TIPSEL;
                    }
                }
                ebs[index].parent = None;
                ebs[index].common.flag &= !BONE_CONNECTED;
            }
            Some(p) => {
                if !from_this_armature || p == index || p >= ebs.len() { return; }
                let mut cur = ebs[p].parent;
                while let Some(c) = cur {
                    if c == index { return; } // would create a cycle
                    cur = ebs[c].parent;
                }
                ebs[index].parent = Some(p);
                let connected = ebs[index].common.use_connect();
                if connected {
                    let ptail = ebs[p].tail;
                    ebs[index].head = ptail;
                }
            }
        }
    }
    // ---- Bone collections ----
    pub fn collection_roots(&self) -> Vec<usize> {
        self.collections.iter().enumerate()
            .filter(|(_, c)| c.parent.is_none()).map(|(i, _)| i).collect()
    }
    pub fn collection_children(&self, index: usize) -> Vec<usize> {
        self.collections.iter().enumerate()
            .filter(|(_, c)| c.parent == Some(index)).map(|(i, _)| i).collect()
    }
    pub fn collection_child_number(&self, index: usize) -> i32 {
        let parent = self.collections.get(index).and_then(|c| c.parent);
        let siblings: Vec<usize> = self.collections.iter().enumerate()
            .filter(|(_, c)| c.parent == parent).map(|(i, _)| i).collect();
        siblings.iter().position(|&i| i == index).map(|p| p as i32).unwrap_or(-1)
    }
    fn is_descendant(&self, index: usize, ancestor: usize) -> bool {
        let mut cur = self.collections.get(index).and_then(|c| c.parent);
        while let Some(c) = cur {
            if c == ancestor { return true; }
            cur = self.collections[c].parent;
        }
        false
    }
    pub fn collection_set_parent(&mut self, index: usize, parent: Option<usize>)
        -> Result<(), String> {
        if index >= self.collections.len() { return Err("Bone collection not found".to_owned()); }
        if let Some(p) = parent {
            if p == index || self.is_descendant(p, index) {
                return Err("Cannot make a bone collection a descendant of itself".to_owned());
            }
        }
        self.collections[index].parent = parent;
        self.refresh_ancestors_visible();
        Ok(())
    }
    pub fn collection_new(&mut self, name: &str, parent: Option<usize>)
        -> Result<usize, String> {
        if let Some(p) = parent {
            if p >= self.collections.len() {
                return Err(format!("Bone collection at index {} not found in Armature '{}'", p, self.name));
            }
        }
        let unique = unique_name(name, self.collections.iter().map(|c| c.name.as_str()));
        self.collections.push(BoneCollection { name: unique, parent, ..Default::default() });
        self.refresh_ancestors_visible();
        Ok(self.collections.len() - 1)
    }
    pub fn collection_remove(&mut self, index: usize) -> Result<BoneCollection, String> {
        if index >= self.collections.len() { return Err("Bone collection not found".to_owned()); }
        // Children become roots; memberships in bones are dropped.
        for c in self.collections.iter_mut() {
            if c.parent == Some(index) { c.parent = None; }
            if let Some(p) = c.parent { if p > index { c.parent = Some(p - 1); } }
        }
        for b in self.bones.iter_mut() {
            b.common.collections.retain(|&ci| ci != index);
            for ci in b.common.collections.iter_mut() { if *ci > index { *ci -= 1; } }
        }
        let removed = self.collections.remove(index);
        self.refresh_solo_active();
        self.refresh_ancestors_visible();
        Ok(removed)
    }
    pub fn collections_move(&mut self, from: i32, to: i32) -> Result<(), String> {
        let count = self.collections.len() as i32;
        if from < 0 || from >= count || to < 0 || to >= count {
            return Err(format!("Cannot move collection from index '{}' to '{}'", from, to));
        }
        if from != to {
            let c = self.collections.remove(from as usize);
            self.collections.insert(to as usize, c);
        }
        Ok(())
    }
    pub fn set_active_collection(&mut self, index: Option<usize>) {
        self.active_collection = index;
        if let Some(i) = index {
            self.active_collection_index = i as i32;
            if let Some(c) = self.collections.get(i) {
                self.active_collection_name = c.name.clone();
            }
        }
    }
    pub fn set_active_collection_index(&mut self, index: i32) {
        self.active_collection_index = index;
        self.active_collection =
            if index >= 0 && (index as usize) < self.collections.len() {
                Some(index as usize)
            } else { None };
        if let Some(c) = self.active_collection.and_then(|i| self.collections.get(i)) {
            self.active_collection_name = c.name.clone();
        }
    }
    pub fn active_collection_index_range(&self) -> (i32, i32) {
        (0, (self.collections.len() as i32 - 1).max(0))
    }
    pub fn set_active_collection_name(&mut self, name: &str) {
        if let Some(i) = self.collections.iter().position(|c| c.name == name) {
            self.set_active_collection(Some(i));
        }
        self.active_collection_name = name.to_owned();
    }
    pub fn collection_rename(&mut self, index: usize, name: &str) {
        if index >= self.collections.len() { return; }
        let others: Vec<String> = self.collections.iter().enumerate()
            .filter(|(i, _)| *i != index).map(|(_, c)| c.name.clone()).collect();
        self.collections[index].name =
            unique_name(name, others.iter().map(|s| s.as_str()));
    }
    fn refresh_ancestors_visible(&mut self) {
        for i in 0..self.collections.len() {
            let mut visible = true;
            let mut cur = self.collections[i].parent;
            while let Some(p) = cur {
                if !self.collections[p].is_visible() { visible = false; break; }
                cur = self.collections[p].parent;
            }
            set_flag(&mut self.collections[i].flags, BONE_COLLECTION_ANCESTORS_VISIBLE, visible);
        }
    }
    pub fn collection_set_visible(&mut self, index: usize, visible: bool) {
        if let Some(c) = self.collections.get_mut(index) {
            set_flag(&mut c.flags, BONE_COLLECTION_VISIBLE, visible);
        }
        self.refresh_ancestors_visible();
    }
    pub fn collection_is_visible_effectively(&self, index: usize) -> bool {
        let c = match self.collections.get(index) { Some(c) => c, None => return false };
        if self.flag & ARM_BCOLL_SOLO_ACTIVE != 0 {
            return c.is_solo();
        }
        c.is_visible() && c.flags & BONE_COLLECTION_ANCESTORS_VISIBLE != 0
    }
    fn refresh_solo_active(&mut self) {
        let any = self.collections.iter().any(|c| c.is_solo());
        set_flag(&mut self.flag, ARM_BCOLL_SOLO_ACTIVE, any);
    }
    pub fn collection_set_solo(&mut self, index: usize, solo: bool) {
        if let Some(c) = self.collections.get_mut(index) {
            set_flag(&mut c.flags, BONE_COLLECTION_SOLO, solo);
        }
        self.refresh_solo_active();
    }
    pub fn collection_set_expanded(&mut self, index: usize, expanded: bool) {
        if let Some(c) = self.collections.get_mut(index) {
            set_flag(&mut c.flags, BONE_COLLECTION_EXPANDED, expanded);
        }
    }
    pub fn is_solo_active(&self) -> bool { self.flag & ARM_BCOLL_SOLO_ACTIVE != 0 }
    pub fn collection_is_editable(&self, index: usize) -> bool {
        match self.collections.get(index) {
            Some(c) => !self.linked || c.is_local_override(),
            None => false,
        }
    }
    /// Bones of a collection; empty in edit mode (memberships unsynced).
    pub fn collection_bones(&self, index: usize) -> Vec<usize> {
        if self.is_editmode() { return Vec::new(); }
        self.collections.get(index).map(|c| c.bones.clone()).unwrap_or_default()
    }
    pub fn bone_memberships_clear(&mut self, bone_index: usize) {
        for c in self.collections.iter_mut() {
            c.bones.retain(|&b| b != bone_index);
        }
        if let Some(b) = self.bones.get_mut(bone_index) {
            b.common.collections.clear();
        }
    }
    /// Apply a 4x4 matrix to edit-bone heads/tails (transform function).
    pub fn transform(&mut self, mat: [f32; 16]) {
        fn apply(m: &[f32; 16], v: [f32; 3]) -> [f32; 3] {
            [m[0] * v[0] + m[4] * v[1] + m[8] * v[2] + m[12],
             m[1] * v[0] + m[5] * v[1] + m[9] * v[2] + m[13],
             m[2] * v[0] + m[6] * v[1] + m[10] * v[2] + m[14]]
        }
        if let Some(ebs) = &mut self.edit_bones {
            for eb in ebs.iter_mut() {
                eb.head = apply(&mat, eb.head);
                eb.tail = apply(&mat, eb.tail);
            }
        }
    }
}
fn unique_name<'a>(name: &str, existing: impl Iterator<Item = &'a str>) -> String {
    let existing: Vec<&str> = existing.collect();
    if !existing.contains(&name) { return name.to_owned(); }
    for i in 1.. {
        let cand = format!("{}.{:03}", name, i);
        if !existing.contains(&cand.as_str()) { return cand; }
    }
    unreachable!()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bone_flags_negative_storage() {
        let mut b = BoneCommon::default();
        assert!(b.use_deform() && b.use_inherit_rotation() && b.use_local_location());
        b.set_use_deform(false);
        assert!(!b.use_deform());
        b.set_hide(true);
        b.flag |= BONE_SELECTED;
        b.hide_update();
        assert_eq!(b.flag & BONE_SELECTED, 0);
    }
    #[test]
    fn edit_bone_length_and_parent() {
        let mut arm = Armature { name: "Rig".into(), edit_bones: Some(vec![]), ..Default::default() };
        let a = arm.edit_bone_new("root").unwrap();
        let b = arm.edit_bone_new("child").unwrap();
        arm.set_edit_bone_parent(b, Some(a), true);
        arm.set_edit_bone_connected(b, true);
        let ebs = arm.edit_bones.as_ref().unwrap();
        assert_eq!(ebs[b].head, ebs[a].tail);
        arm.set_edit_bone_parent(a, Some(b), true); // cycle rejected
        assert_eq!(arm.edit_bones.as_ref().unwrap()[a].parent, None);
        let mut eb = EditBone::default();
        eb.set_length(2.0);
        assert!((eb.length() - 2.0).abs() < 1e-6);
    }
    #[test]
    fn collections_visibility_solo() {
        let mut arm = Armature::default();
        let root = arm.collection_new("Root", None).unwrap();
        let child = arm.collection_new("Child", Some(root)).unwrap();
        arm.collection_set_visible(root, false);
        assert!(!arm.collection_is_visible_effectively(child));
        arm.collection_set_solo(child, true);
        assert!(arm.is_solo_active());
        assert!(arm.collection_is_visible_effectively(child));
        assert!(!arm.collection_is_visible_effectively(root));
        assert!(arm.collection_set_parent(root, Some(child)).is_err());
        assert_eq!(enum_by_identifier(INHERIT_SCALE_ITEMS, "ALIGNED").unwrap().value, 5);
        assert!(property("Bone", "name").is_some() || property("Bone/EditBone", "name").is_some());
    }
}


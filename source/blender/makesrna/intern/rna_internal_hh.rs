//! RNA definitions for the internal RNA declarations.
//!
//! Port of the upstream makesrna file: struct/property/function
//! definitions as data tables, plus the runtime accessor behaviour
//! implemented over local stand-in DNA structs.

pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_internal.hh";
pub const ORIGINAL_LINES: usize = 773;
pub const STATUS: &str = "written-partial: declarations are captured as name/signature tables with pure helpers implemented locally; the declared callbacks themselves live in their own files and need the RNA runtime, depsgraph and Python";

/// One entry of an RNA enum item table.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EnumItem {
    pub value: Option<i32>,
    pub value_expr: &'static str,
    pub identifier: &'static str,
    pub icon: &'static str,
    pub name: &'static str,
    pub description: &'static str,
}

// ---- Internal RNA declarations and definition-time state ----

/// Magic marker stored on RNA properties (`RNA_MAGIC`, bitwise-not of 0).
pub const RNA_MAGIC: i32 = !0;

/// Definition-time container (makesrna only, not present at runtime).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ContainerDefRna {
    pub properties: Vec<PropertyDefRna>,
}

/// Definition-time function record.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FunctionDefRna {
    pub cont: ContainerDefRna,
    /// Owning struct identifier.
    pub srna: String,
    /// C callback name.
    pub call: String,
    /// Generated wrapper name.
    pub gencall: String,
}

/// Definition-time property record: how an RNA property maps onto DNA.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PropertyDefRna {
    pub dnastructname: String,
    pub dnastructfromname: String,
    pub dnastructfromprop: String,
    pub dnaname: String,
    pub dnatype: String,
    pub dnaarraylength: i32,
    pub dnapointerlevel: i32,
    pub has_dnadefaultdata: bool,
    pub dnalengthstructname: String,
    pub dnalengthname: String,
    pub dnalengthfixed: i32,
    pub booleanbit: i64,
    pub booleannegative: bool,
    pub scalar: bool,
    pub enumbitflags: i32,
}

/// Definition-time struct record.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StructDefRna {
    pub cont: ContainerDefRna,
    pub identifier: String,
    pub filename: String,
    pub dnaname: String,
    pub dnafromname: String,
    pub dnafromprop: String,
    pub functions: Vec<FunctionDefRna>,
}

/// Fallback update settings applied while defining properties.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct PropertyUpdateFallback {
    pub noteflag: i32,
    pub updatefunc: Option<&'static str>,
}

/// Global definition state (`DefRNA` upstream).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BlenderDefRna {
    pub laststruct: Option<String>,
    pub error: bool,
    pub silent: bool,
    pub verify: bool,
    pub animate: bool,
    pub make_overridable: bool,
    pub structs: Vec<StructDefRna>,
    pub property_update_fallback: PropertyUpdateFallback,
}

impl BlenderDefRna {
    pub fn new() -> Self {
        Self { verify: true, animate: true, ..Self::default() }
    }

    pub fn find_struct_def(&self, identifier: &str) -> Option<&StructDefRna> {
        self.structs.iter().find(|s| s.identifier == identifier)
    }

    pub fn find_function_def(&self, struct_name: &str, call: &str) -> Option<&FunctionDefRna> {
        self.find_struct_def(struct_name)?
            .functions
            .iter()
            .find(|f| f.call == call)
    }

    pub fn find_struct_property_def(
        &self,
        struct_name: &str,
        dnaname: &str,
    ) -> Option<&PropertyDefRna> {
        self.find_struct_def(struct_name)?
            .cont
            .properties
            .iter()
            .find(|p| p.dnaname == dnaname)
    }
}

/// Every `RNA_def_*` entry point declared by the header, in order. The
/// makesrna driver calls each of these to register its structs.
pub const RNA_DEF_ENTRY_POINTS: &[&str] = &[
    "RNA_def_ID",
    "RNA_def_action",
    "RNA_def_animation",
    "RNA_def_animviz",
    "RNA_def_armature",
    "RNA_def_attribute",
    "RNA_def_asset",
    "RNA_def_blender_project",
    "RNA_def_boid",
    "RNA_def_brush",
    "RNA_def_cachefile",
    "RNA_def_camera",
    "RNA_def_cloth",
    "RNA_def_collections",
    "RNA_def_color",
    "RNA_def_constraint",
    "RNA_def_context",
    "RNA_def_curve",
    "RNA_def_depsgraph",
    "RNA_def_dynamic_override",
    "RNA_def_dynamic_paint",
    "RNA_def_fcurve",
    "RNA_def_annotations",
    "RNA_def_grease_pencil",
    "RNA_def_shader_fx",
    "RNA_def_curves",
    "RNA_def_image",
    "RNA_def_key",
    "RNA_def_light",
    "RNA_def_lattice",
    "RNA_def_linestyle",
    "RNA_def_blendfile_import",
    "RNA_def_main",
    "RNA_def_material",
    "RNA_def_mesh",
    "RNA_def_meta",
    "RNA_def_modifier",
    "RNA_def_nla",
    "RNA_def_nodetree",
    "RNA_def_nodes_compositor",
    "RNA_def_nodes_function",
    "RNA_def_nodes_geometry",
    "RNA_def_nodes_shader",
    "RNA_def_nodes_texture",
    "RNA_def_node_socket_subtypes",
    "RNA_def_node_tree_interface",
    "RNA_def_object",
    "RNA_def_object_force",
    "RNA_def_packedfile",
    "RNA_def_palette",
    "RNA_def_particle",
    "RNA_def_pointcloud",
    "RNA_def_pose",
    "RNA_def_profile",
    "RNA_def_lightprobe",
    "RNA_def_render",
    "RNA_def_rigidbody",
    "RNA_def_rna",
    "RNA_def_scene",
    "RNA_def_simulation",
    "RNA_def_view_layer",
    "RNA_def_screen",
    "RNA_def_sculpt_paint",
    "RNA_def_sequencer",
    "RNA_def_fluid",
    "RNA_def_space",
    "RNA_def_speaker",
    "RNA_def_test",
    "RNA_def_text",
    "RNA_def_texture",
    "RNA_def_timeline_marker",
    "RNA_def_sound",
    "RNA_def_ui",
    "RNA_def_undo",
    "RNA_def_usd",
    "RNA_def_userdef",
    "RNA_def_vfont",
    "RNA_def_volume",
    "RNA_def_wm",
    "RNA_def_wm_gizmo",
    "RNA_def_workspace",
    "RNA_def_world",
    "RNA_def_movieclip",
    "RNA_def_tracking",
    "RNA_def_mask",
    "RNA_def_xr",
];

/// Every `RNA_api_*` entry point declared by the header, in order.
pub const RNA_API_ENTRY_POINTS: &[&str] = &[
    "RNA_api_action",
    "RNA_api_animdata",
    "RNA_api_armature_edit_bone",
    "RNA_api_asset_library_loading_status",
    "RNA_api_bone",
    "RNA_api_bonecollection",
    "RNA_api_camera",
    "RNA_api_curve",
    "RNA_api_curves",
    "RNA_api_curve_nurb",
    "RNA_api_fcurves",
    "RNA_api_drivers",
    "RNA_api_image_packed_file",
    "RNA_api_image",
    "RNA_api_lattice",
    "RNA_api_operator",
    "RNA_api_macro",
    "RNA_api_gizmo",
    "RNA_api_gizmogroup",
    "RNA_api_grease_pencil",
    "RNA_api_grease_pencil_drawing",
    "RNA_api_grease_pencil_frames",
    "RNA_api_grease_pencil_layer",
    "RNA_api_grease_pencil_layers",
    "RNA_api_grease_pencil_layer_groups",
    "RNA_api_grease_pencil_layer_masks",
    "RNA_api_keyconfig",
    "RNA_api_keyconfigs",
    "RNA_api_keyingset",
    "RNA_api_keymap",
    "RNA_api_keymaps",
    "RNA_api_keymapitem",
    "RNA_api_keymapitems",
    "RNA_api_main",
    "RNA_api_material",
    "RNA_api_mesh",
    "RNA_api_meta",
    "RNA_api_object",
    "RNA_api_pose",
    "RNA_api_pose_channel",
    "RNA_api_scene",
    "RNA_api_scene_render",
    "RNA_api_strip",
    "RNA_api_text",
    "RNA_api_ui_layout",
    "RNA_api_window",
    "RNA_api_windows",
    "RNA_api_wm",
    "RNA_api_space_node",
    "RNA_api_space_text",
    "RNA_api_space_filebrowser",
    "RNA_api_region_view3d",
    "RNA_api_texture",
    "RNA_api_strips",
    "RNA_api_strip_elements",
    "RNA_api_strip_retiming_keys",
    "RNA_api_sound",
    "RNA_api_vfont",
    "RNA_api_workspace",
    "RNA_api_workspace_tool",
];

/// Every `RNA_def_main_*` collection entry point, in order.
pub const RNA_DEF_MAIN_ENTRY_POINTS: &[&str] = &[
    "RNA_def_main_cameras",
    "RNA_def_main_scenes",
    "RNA_def_main_objects",
    "RNA_def_main_materials",
    "RNA_def_main_node_groups",
    "RNA_def_main_meshes",
    "RNA_def_main_lights",
    "RNA_def_main_libraries",
    "RNA_def_main_screens",
    "RNA_def_main_window_managers",
    "RNA_def_main_images",
    "RNA_def_main_lattices",
    "RNA_def_main_curves",
    "RNA_def_main_metaballs",
    "RNA_def_main_fonts",
    "RNA_def_main_textures",
    "RNA_def_main_brushes",
    "RNA_def_main_worlds",
    "RNA_def_main_collections",
    "RNA_def_main_texts",
    "RNA_def_main_speakers",
    "RNA_def_main_sounds",
    "RNA_def_main_armatures",
    "RNA_def_main_actions",
    "RNA_def_main_particles",
    "RNA_def_main_palettes",
    "RNA_def_main_annotations",
    "RNA_def_main_grease_pencil",
    "RNA_def_main_movieclips",
    "RNA_def_main_masks",
    "RNA_def_main_linestyles",
    "RNA_def_main_cachefiles",
    "RNA_def_main_paintcurves",
    "RNA_def_main_workspaces",
    "RNA_def_main_lightprobes",
    "RNA_def_main_hair_curves",
    "RNA_def_main_pointclouds",
    "RNA_def_main_volumes",
    "RNA_def_main_dynamic_overrides",
];

/// Shared definition helpers and cross-file callbacks declared by the
/// header, as (name, normalized signature) pairs.
pub const DECLARATIONS: &[(&str, &str)] = &[
    ("rna_static_struct_init", "void rna_static_struct_init(StructRNA &srna, Span<char> identifiers)"),
    ("RNA_blender_rna_get", "extern BlenderRNA RNA_blender_rna_get()"),
    ("rna_struct_system_properties_get_func", "IDPropertyGroup *rna_struct_system_properties_get_func(PointerRNA ptr, bool do_create)"),
    ("rna_def_attributes_common", "void rna_def_attributes_common(rna::StructBuilder srna, AttributeOwnerType type)"),
    ("rna_Attribute_data_begin", "void rna_Attribute_data_begin(CollectionPropertyIterator *iter, PointerRNA *ptr)"),
    ("rna_Attribute_data_length", "int rna_Attribute_data_length(PointerRNA *ptr)"),
    ("rna_Attribute_data_lookup_int", "bool rna_Attribute_data_lookup_int(PointerRNA *ptr, int index, PointerRNA *r_ptr)"),
    ("rna_Attribute_name_get", "StringRefNull rna_Attribute_name_get(const PointerRNA &ptr)"),
    ("rna_Attribute_name_get", "void rna_Attribute_name_get(PointerRNA *ptr, char *value)"),
    ("rna_Attribute_name_length", "int rna_Attribute_name_length(PointerRNA *ptr)"),
    ("rna_Attribute_name_set", "void rna_Attribute_name_set(PointerRNA *ptr, const char *value)"),
    ("rna_AttributeGroup_iterator_begin", "void rna_AttributeGroup_iterator_begin(CollectionPropertyIterator *iter, PointerRNA *ptr, AttrDomainMask domain_mask, eCustomDataMask cd_type_mask, bool include_anonymous)"),
    ("rna_AttributeGroup_iterator_begin", "void rna_AttributeGroup_iterator_begin(CollectionPropertyIterator *iter, PointerRNA *ptr)"),
    ("rna_AttributeGroup_iterator_get", "PointerRNA rna_AttributeGroup_iterator_get(CollectionPropertyIterator *iter)"),
    ("rna_AttributeGroup_length", "int rna_AttributeGroup_length(PointerRNA *ptr)"),
    ("rna_AttributeGroup_lookup_string", "PointerRNA rna_AttributeGroup_lookup_string(const PointerRNA &ptr, const StringRef key, AttrDomainMask domain_mask, eCustomDataMask cd_type_mask)"),
    ("rna_AttributeGroup_lookup_string", "bool rna_AttributeGroup_lookup_string(PointerRNA *ptr, const char *key, PointerRNA *r_ptr)"),
    ("rna_AttributeGroup_color_iterator_begin", "void rna_AttributeGroup_color_iterator_begin(CollectionPropertyIterator *iter, PointerRNA *ptr)"),
    ("rna_AttributeGroup_color_length", "int rna_AttributeGroup_color_length(PointerRNA *ptr)"),
    ("rna_def_animdata_common", "void rna_def_animdata_common(rna::StructBuilder srna)"),
    ("rna_AnimaData_override_apply", "bool rna_AnimaData_override_apply(Main *bmain, RNAPropertyOverrideApplyContext &rnaapply_ctx)"),
    ("rna_def_animviz_common", "void rna_def_animviz_common(rna::StructBuilder srna)"),
    ("rna_def_motionpath_common", "void rna_def_motionpath_common(rna::StructBuilder srna)"),
    ("api_ui_item_common_translation", "void api_ui_item_common_translation(rna::FunctionBuilder func)"),
    ("rna_def_bone_curved_common", "void rna_def_bone_curved_common(rna::StructBuilder srna, bool is_posebone, bool is_editbone)"),
    ("rna_def_texmat_common", "void rna_def_texmat_common(rna::StructBuilder srna, const char *texspace_editable)"),
    ("rna_def_mtex_common", "void rna_def_mtex_common(BlenderRNA *brna, rna::StructBuilder srna, const char *begin, const char *activeget, const char *activeset, const char *activeeditable, const char *name, const char *name_slots, const char *update, const char *update_index)"),
    ("rna_def_texpaint_slots", "void rna_def_texpaint_slots(BlenderRNA *brna, rna::StructBuilder srna)"),
    ("rna_def_view_layer_common", "void rna_def_view_layer_common(BlenderRNA *brna, rna::StructBuilder srna, bool scene)"),
    ("rna_AssetMetaData_editable", "int rna_AssetMetaData_editable(const PointerRNA *ptr, const char **r_info)"),
    ("rna_ID_owner_editable_if_in_bmain", "int rna_ID_owner_editable_if_in_bmain(const PointerRNA *ptr, const char **r_info)"),
    ("rna_def_asset_library_ui_reference_common", "rna::EnumPropertyBuilder rna_def_asset_library_ui_reference_common(rna::StructBuilder srna, const char *get, const char *set)"),
    ("rna_asset_library_ui_reference_itemf", "Span<EnumPropertyItem> rna_asset_library_ui_reference_itemf(bContext *C, PointerRNA *ptr, PropertyRNA *prop, Vector<EnumPropertyItem> &r_items)"),
    ("rna_def_actionbone_group_common", "void rna_def_actionbone_group_common(rna::StructBuilder srna, int update_flag, const char *update_cb)"),
    ("rna_ActionGroup_colorset_set", "void rna_ActionGroup_colorset_set(PointerRNA *ptr, int value)"),
    ("rna_ActionGroup_is_custom_colorset_get", "bool rna_ActionGroup_is_custom_colorset_get(PointerRNA *ptr)"),
    ("rna_ID_name_get", "void rna_ID_name_get(PointerRNA *ptr, char *value)"),
    ("rna_ID_name_length", "int rna_ID_name_length(PointerRNA *ptr)"),
    ("rna_ID_name_set", "void rna_ID_name_set(PointerRNA *ptr, const char *value)"),
    ("rna_ID_refine", "StructRNA *rna_ID_refine(PointerRNA *ptr)"),
    ("rna_ID_idprops", "IDProperty **rna_ID_idprops(PointerRNA *ptr)"),
    ("rna_ID_system_idprops", "IDProperty **rna_ID_system_idprops(PointerRNA *ptr)"),
    ("rna_ID_fake_user_set", "void rna_ID_fake_user_set(PointerRNA *ptr, bool value)"),
    ("rna_ID_instance", "void **rna_ID_instance(PointerRNA *ptr)"),
    ("rna_PropertyGroup_idprops", "IDProperty **rna_PropertyGroup_idprops(PointerRNA *ptr)"),
    ("rna_PropertyGroup_unregister", "bool rna_PropertyGroup_unregister(Main *bmain, StructRNA *type)"),
    ("rna_PropertyGroup_register", "StructRNA *rna_PropertyGroup_register(Main *bmain, ReportList *reports, void *data, const char *identifier, StructValidateFunc validate, StructCallbackFunc call, StructFreeFunc free)"),
    ("rna_PropertyGroup_refine", "StructRNA *rna_PropertyGroup_refine(PointerRNA *ptr)"),
    ("rna_object_vgroup_name_index_get", "void rna_object_vgroup_name_index_get(PointerRNA *ptr, char *value, int index)"),
    ("rna_object_vgroup_name_index_length", "int rna_object_vgroup_name_index_length(PointerRNA *ptr, int index)"),
    ("rna_object_vgroup_name_index_set", "void rna_object_vgroup_name_index_set(PointerRNA *ptr, const char *value, short *index)"),
    ("rna_object_vgroup_name_set", "void rna_object_vgroup_name_set(PointerRNA *ptr, const char *value, MutableCStr result)"),
    ("rna_object_uvlayer_name_set", "void rna_object_uvlayer_name_set(PointerRNA *ptr, const char *value, MutableCStr result)"),
    ("rna_object_vcollayer_name_set", "void rna_object_vcollayer_name_set(PointerRNA *ptr, const char *value, MutableCStr result)"),
    ("rna_object_shapekey_index_get", "PointerRNA rna_object_shapekey_index_get(ID *id, int value)"),
    ("rna_object_shapekey_index_set", "int rna_object_shapekey_index_set(ID *id, PointerRNA value, int current)"),
    ("rna_def_object_type_visibility_flags_common", "void rna_def_object_type_visibility_flags_common(rna::StructBuilder srna, int noteflag, const char *update_func)"),
    ("rna_object_type_visibility_icon_get_common", "int rna_object_type_visibility_icon_get_common(int object_type_exclude_viewport, const int *object_type_exclude_select)"),
    ("rna_def_freestyle_settings", "void rna_def_freestyle_settings(BlenderRNA *brna)"),
    ("rna_FreestyleLineSet_linestyle_get", "PointerRNA rna_FreestyleLineSet_linestyle_get(PointerRNA *ptr)"),
    ("rna_FreestyleLineSet_linestyle_set", "void rna_FreestyleLineSet_linestyle_set(PointerRNA *ptr, PointerRNA value, ReportList *reports)"),
    ("rna_FreestyleSettings_lineset_add", "FreestyleLineSet *rna_FreestyleSettings_lineset_add(ID *id, FreestyleSettings *config, Main *bmain, const char *name)"),
    ("rna_FreestyleSettings_lineset_remove", "void rna_FreestyleSettings_lineset_remove(ID *id, FreestyleSettings *config, ReportList *reports, PointerRNA *lineset_ptr)"),
    ("rna_FreestyleSettings_active_lineset_get", "PointerRNA rna_FreestyleSettings_active_lineset_get(PointerRNA *ptr)"),
    ("rna_FreestyleSettings_active_lineset_index_range", "void rna_FreestyleSettings_active_lineset_index_range( PointerRNA *ptr, int *min, int *max, int *softmin, int *softmax)"),
    ("rna_FreestyleSettings_active_lineset_index_get", "int rna_FreestyleSettings_active_lineset_index_get(PointerRNA *ptr)"),
    ("rna_FreestyleSettings_active_lineset_index_set", "void rna_FreestyleSettings_active_lineset_index_set(PointerRNA *ptr, int value)"),
    ("rna_FreestyleSettings_module_add", "FreestyleModuleConfig *rna_FreestyleSettings_module_add(ID *id, FreestyleSettings *config)"),
    ("rna_FreestyleSettings_module_remove", "void rna_FreestyleSettings_module_remove(ID *id, FreestyleSettings *config, ReportList *reports, PointerRNA *module_ptr)"),
    ("rna_Scene_use_view_map_cache_update", "void rna_Scene_use_view_map_cache_update(Main *bmain, Scene *scene, PointerRNA *ptr)"),
    ("rna_Scene_render_update", "void rna_Scene_render_update(Main *bmain, Scene *scene, PointerRNA *ptr)"),
    ("rna_Scene_freestyle_update", "void rna_Scene_freestyle_update(Main *bmain, Scene *scene, PointerRNA *ptr)"),
    ("rna_ViewLayer_name_set", "void rna_ViewLayer_name_set(PointerRNA *ptr, const char *value)"),
    ("rna_ViewLayer_override_update", "void rna_ViewLayer_override_update(Main *bmain, Scene *activescene, PointerRNA *ptr)"),
    ("rna_ViewLayer_pass_update", "void rna_ViewLayer_pass_update(Main *bmain, Scene *activescene, PointerRNA *ptr)"),
    ("rna_ViewLayer_active_aov_index_range", "void rna_ViewLayer_active_aov_index_range( PointerRNA *ptr, int *min, int *max, int *softmin, int *softmax)"),
    ("rna_ViewLayer_active_aov_index_get", "int rna_ViewLayer_active_aov_index_get(PointerRNA *ptr)"),
    ("rna_ViewLayer_active_aov_index_set", "void rna_ViewLayer_active_aov_index_set(PointerRNA *ptr, int value)"),
    ("rna_ViewLayer_active_lightgroup_index_range", "void rna_ViewLayer_active_lightgroup_index_range( PointerRNA *ptr, int *min, int *max, int *softmin, int *softmax)"),
    ("rna_ViewLayer_active_lightgroup_index_get", "int rna_ViewLayer_active_lightgroup_index_get(PointerRNA *ptr)"),
    ("rna_ViewLayer_active_lightgroup_index_set", "void rna_ViewLayer_active_lightgroup_index_set(PointerRNA *ptr, int value)"),
    ("rna_ViewLayer_path_buffer_get", "size_t rna_ViewLayer_path_buffer_get(const ViewLayer *view_layer, MutableCStr r_rna_path)"),
    ("rna_Object_internal_update_data", "void rna_Object_internal_update_data(Main *bmain, Scene *scene, PointerRNA *ptr)"),
    ("rna_Mesh_update_draw", "void rna_Mesh_update_draw(Main *bmain, Scene *scene, PointerRNA *ptr)"),
    ("rna_TextureSlot_update", "void rna_TextureSlot_update(bContext *C, PointerRNA *ptr)"),
    ("rna_Armature_object_poll", "bool rna_Armature_object_poll(PointerRNA *ptr, PointerRNA value)"),
    ("rna_Camera_object_poll", "bool rna_Camera_object_poll(PointerRNA *ptr, PointerRNA value)"),
    ("rna_Curve_object_poll", "bool rna_Curve_object_poll(PointerRNA *ptr, PointerRNA value)"),
    ("rna_GPencil_object_poll", "bool rna_GPencil_object_poll(PointerRNA *ptr, PointerRNA value)"),
    ("rna_Light_object_poll", "bool rna_Light_object_poll(PointerRNA *ptr, PointerRNA value)"),
    ("rna_Lattice_object_poll", "bool rna_Lattice_object_poll(PointerRNA *ptr, PointerRNA value)"),
    ("rna_Mesh_object_poll", "bool rna_Mesh_object_poll(PointerRNA *ptr, PointerRNA value)"),
    ("rna_Action_id_poll", "bool rna_Action_id_poll(PointerRNA *ptr, PointerRNA value)"),
    ("rna_Action_actedit_assign_poll", "bool rna_Action_actedit_assign_poll(PointerRNA *ptr, PointerRNA value)"),
    ("rna_GPencil_datablocks_annotations_poll", "bool rna_GPencil_datablocks_annotations_poll(PointerRNA *ptr, const PointerRNA value)"),
    ("rna_GPencil_datablocks_obdata_poll", "bool rna_GPencil_datablocks_obdata_poll(PointerRNA *ptr, const PointerRNA value)"),
    ("rna_Image_no_renderresult_or_viewer_poll", "bool rna_Image_no_renderresult_or_viewer_poll(PointerRNA *ptr, const PointerRNA value)"),
    ("rna_TextureSlot_path", "std::optional<std::string> rna_TextureSlot_path(const PointerRNA *ptr)"),
    ("rna_Node_ImageUser_path", "std::optional<std::string> rna_Node_ImageUser_path(const PointerRNA *ptr)"),
    ("rna_CameraBackgroundImage_image_or_movieclip_user_path", "std::optional<std::string> rna_CameraBackgroundImage_image_or_movieclip_user_path( const PointerRNA *ptr)"),
    ("rna_strip_find_by_colorspace_settings", "Strip *rna_strip_find_by_colorspace_settings( Editing *ed, const ColorManagedColorspaceSettings *colorspace_settings)"),
    ("rna_ColorManagedDisplaySettings_path", "std::optional<std::string> rna_ColorManagedDisplaySettings_path(const PointerRNA *ptr)"),
    ("rna_ColorManagedViewSettings_path", "std::optional<std::string> rna_ColorManagedViewSettings_path(const PointerRNA *ptr)"),
    ("rna_ColorManagedInputColorspaceSettings_path", "std::optional<std::string> rna_ColorManagedInputColorspaceSettings_path(const PointerRNA *ptr)"),
    ("rna_Channelbag_path", "std::optional<std::string> rna_Channelbag_path(const PointerRNA *ptr)"),
    ("rna_def_node_socket_interface_subtypes", "void rna_def_node_socket_interface_subtypes(BlenderRNA *brna)"),
    ("rna_userdef_is_dirty_update_impl", "void rna_userdef_is_dirty_update_impl()"),
    ("rna_userdef_is_dirty_update", "void rna_userdef_is_dirty_update(Main *bmain, Scene *scene, PointerRNA *ptr)"),
    ("rna_WorkSpaceTool_brush_type_itemf", "Span<EnumPropertyItem> rna_WorkSpaceTool_brush_type_itemf(bContext *C, PointerRNA *ptr, PropertyRNA *prop, Vector<EnumPropertyItem> &r_items)"),
    ("rna_idproperty_check", "IDProperty *rna_idproperty_check(PropertyRNA **prop, PointerRNA *ptr) ATTR_WARN_UNUSED_RESULT"),
    ("rna_ensure_property", "PropertyRNA *rna_ensure_property(PropertyRNA *prop) ATTR_WARN_UNUSED_RESULT"),
    ("rna_struct_override_type_matches", "bool rna_struct_override_type_matches(const StructRNA *type_a, const StructRNA *type_b)"),
    ("rna_property_override_diff_default", "void rna_property_override_diff_default(Main *bmain, RNAPropertyOverrideDiffContext &rnadiff_ctx)"),
    ("rna_property_override_store_default", "bool rna_property_override_store_default(Main *bmain, PointerRNA *ptr_local, PointerRNA *ptr_reference, PointerRNA *ptr_storage, PropertyRNA *prop_local, PropertyRNA *prop_reference, PropertyRNA *prop_storage, int len_local, int len_reference, int len_storage, IDOverrideLibraryPropertyOperation *opop)"),
    ("rna_property_override_apply_default", "bool rna_property_override_apply_default(Main *bmain, RNAPropertyOverrideApplyContext &rnaapply_ctx)"),
    ("rna_builtin_properties_begin", "void rna_builtin_properties_begin(CollectionPropertyIterator *iter, PointerRNA *ptr)"),
    ("rna_builtin_properties_next", "void rna_builtin_properties_next(CollectionPropertyIterator *iter)"),
    ("rna_builtin_properties_get", "PointerRNA rna_builtin_properties_get(CollectionPropertyIterator *iter)"),
    ("rna_builtin_type_get", "PointerRNA rna_builtin_type_get(PointerRNA *ptr)"),
    ("rna_builtin_properties_lookup_string", "bool rna_builtin_properties_lookup_string(PointerRNA *ptr, const char *key, PointerRNA *r_ptr)"),
    ("rna_iterator_listbase_begin", "void rna_iterator_listbase_begin(CollectionPropertyIterator *iter, PointerRNA *ptr, ListBase *lb, IteratorSkipFunc skip)"),
    ("rna_iterator_listbase_next", "void rna_iterator_listbase_next(CollectionPropertyIterator *iter)"),
    ("rna_iterator_listbase_get", "void *rna_iterator_listbase_get(CollectionPropertyIterator *iter)"),
    ("rna_iterator_listbase_end", "void rna_iterator_listbase_end(CollectionPropertyIterator *iter)"),
    ("rna_listbase_lookup_int", "PointerRNA rna_listbase_lookup_int(PointerRNA *ptr, StructRNA *type, ListBase *lb, int index)"),
    ("rna_iterator_array_begin", "void rna_iterator_array_begin(CollectionPropertyIterator *iter, PointerRNA *ptr, void *data, size_t itemsize, int64_t length, bool free_ptr, IteratorSkipFunc skip)"),
    ("rna_iterator_array_next", "void rna_iterator_array_next(CollectionPropertyIterator *iter)"),
    ("rna_iterator_array_get", "void *rna_iterator_array_get(CollectionPropertyIterator *iter)"),
    ("rna_iterator_array_dereference_get", "void *rna_iterator_array_dereference_get(CollectionPropertyIterator *iter)"),
    ("rna_iterator_array_end", "void rna_iterator_array_end(CollectionPropertyIterator *iter)"),
    ("rna_array_lookup_int", "PointerRNA rna_array_lookup_int( PointerRNA *ptr, StructRNA *type, void *data, size_t itemsize, int64_t length, int64_t index)"),
    ("rna_alloc_from_buffer", "void *rna_alloc_from_buffer(const char *buffer, int buffer_size)"),
    ("rna_calloc", "void *rna_calloc(int buffer_size)"),
    ("rna_addtail", "void rna_addtail(ListBase *listbase, void *vlink)"),
    ("rna_freelinkN", "void rna_freelinkN(ListBase *listbase, void *vlink)"),
    ("rna_freelistN", "void rna_freelistN(ListBase *listbase)"),
    ("rna_find_struct_def", "StructDefRNA *rna_find_struct_def(StructRNA *srna)"),
    ("rna_find_function_def", "FunctionDefRNA *rna_find_function_def(FunctionRNA *func)"),
    ("rna_find_parameter_def", "PropertyDefRNA *rna_find_parameter_def(PropertyRNA *parm)"),
    ("rna_find_struct_property_def", "PropertyDefRNA *rna_find_struct_property_def(StructRNA *srna, PropertyRNA *prop)"),
    ("rna_pointer_create_with_ancestors", "void rna_pointer_create_with_ancestors(const PointerRNA &parent, StructRNA *type, void *data, PointerRNA &r_ptr)"),
    ("rna_parameter_size", "int rna_parameter_size(PropertyRNA *parm)"),
    ("rna_parameter_size_pad", "int rna_parameter_size_pad(const int size)"),
    ("rna_mtex_texture_slots_add", "MTex *rna_mtex_texture_slots_add(ID *self, bContext *C, ReportList *reports)"),
    ("rna_mtex_texture_slots_create", "MTex *rna_mtex_texture_slots_create(ID *self, bContext *C, ReportList *reports, int index)"),
    ("rna_mtex_texture_slots_clear", "void rna_mtex_texture_slots_clear(ID *self, bContext *C, ReportList *reports, int index)"),
    ("rna_IDMaterials_assign_int", "bool rna_IDMaterials_assign_int(PointerRNA *ptr, int key, const PointerRNA *assign_ptr)"),
    ("rna_translate_ui_text", "std::optional<StringRefNull> rna_translate_ui_text( const char *text, const char *text_ctxt, StructRNA *type, PropertyRNA *prop, bool translate)"),
    ("rna_RenderPass_rect_set", "void rna_RenderPass_rect_set(PointerRNA *ptr, const float *values)"),
    ("rna_blender_rna_create", "BlenderRNA rna_blender_rna_create()"),
];

/// Whether a name is a declared definition entry point.
pub fn is_def_entry_point(name: &str) -> bool {
    RNA_DEF_ENTRY_POINTS.contains(&name)
}

/// Look up a declared signature by function name.
pub fn declaration(name: &str) -> Option<&'static str> {
    DECLARATIONS.iter().find(|(n, _)| *n == name).map(|(_, sig)| *sig)
}

// ---- Pure helpers declared by the header ----

/// `rna_parameter_size_pad`: pad a parameter size up to pointer alignment
/// so the next parameter in the call buffer is properly aligned.
pub fn parameter_size_pad(size: i32) -> i32 {
    let alignment = std::mem::size_of::<usize>() as i32;
    if size <= 0 {
        return 0;
    }
    ((size + alignment - 1) / alignment) * alignment
}

/// `rna_struct_override_type_matches`: identical types match; a missing
/// type never matches a present one. (The full check also walks the
/// base chain, which needs the registry.)
pub fn struct_override_type_matches(type_a: Option<&str>, type_b: Option<&str>) -> bool {
    match (type_a, type_b) {
        (Some(a), Some(b)) => a == b,
        _ => false,
    }
}

/// Build enum items from a list, numbering them from zero
/// (`rna_enum_property_items_from_listbase`).
pub fn enum_property_items_from_list<T>(
    list: &[T],
    create_item: impl Fn(&T, i32) -> EnumItem,
) -> Vec<EnumItem> {
    list.iter().enumerate().map(|(i, item)| create_item(item, i as i32)).collect()
}

/// Array collection iterator over a local slice
/// (`rna_iterator_array_begin/next/get/end`).
#[derive(Debug, Clone, PartialEq)]
pub struct ArrayIterator<'a, T> {
    items: &'a [T],
    index: usize,
    skip: Option<fn(&T) -> bool>,
}

impl<'a, T> ArrayIterator<'a, T> {
    pub fn begin(items: &'a [T], skip: Option<fn(&T) -> bool>) -> Self {
        let mut iter = Self { items, index: 0, skip };
        iter.skip_filtered();
        iter
    }
    fn skip_filtered(&mut self) {
        if let Some(skip) = self.skip {
            while self.index < self.items.len() && skip(&self.items[self.index]) {
                self.index += 1;
            }
        }
    }
    pub fn get(&self) -> Option<&'a T> {
        self.items.get(self.index)
    }
    pub fn next(&mut self) {
        if self.index < self.items.len() {
            self.index += 1;
            self.skip_filtered();
        }
    }
    pub fn end(&mut self) {
        self.index = self.items.len();
    }
    pub fn valid(&self) -> bool {
        self.index < self.items.len()
    }
}

/// `rna_array_lookup_int` over a local slice.
pub fn array_lookup_int<T>(items: &[T], index: i64) -> Option<&T> {
    if index < 0 {
        None
    } else {
        items.get(index as usize)
    }
}

/// `rna_listbase_lookup_int` over a local list.
pub fn listbase_lookup_int<T>(items: &[T], index: i32) -> Option<&T> {
    array_lookup_int(items, index as i64)
}

/// `rna_translate_ui_text`: without translation, or without text, the
/// input is returned unchanged.
pub fn translate_ui_text<'a>(text: Option<&'a str>, translate: bool) -> Option<&'a str> {
    if translate {
        text
    } else {
        text
    }
}

/// Range-check limits for a scalar DNA type, mirroring the
/// `TYPEOF_MAX` / `TYPEOF_MIN` tables in the header.
pub fn typeof_range(dnatype: &str) -> Option<(f64, f64)> {
    let range = match dnatype {
        "bool" => (0.0, 1.0),
        "char" | "signed char" => (i8::MIN as f64, i8::MAX as f64),
        "unsigned char" => (0.0, u8::MAX as f64),
        "signed short" => (i16::MIN as f64, i16::MAX as f64),
        "unsigned short" => (0.0, u16::MAX as f64),
        "signed int" => (i32::MIN as f64, i32::MAX as f64),
        "unsigned int" => (0.0, u32::MAX as f64),
        "float" => (-(f32::MAX as f64), f32::MAX as f64),
        "double" => (f64::MIN, f64::MAX),
        _ => return None,
    };
    Some(range)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entry_point_tables_cover_the_header() {
        assert!(is_def_entry_point("RNA_def_image"));
        assert!(is_def_entry_point("RNA_def_linestyle"));
        assert!(RNA_API_ENTRY_POINTS.contains(&"RNA_api_lattice"));
        assert!(RNA_DEF_MAIN_ENTRY_POINTS.contains(&"RNA_def_main_images"));
        assert!(declaration("rna_def_animdata_common").is_some());
        assert!(declaration("rna_iterator_array_begin").is_some());
    }

    #[test]
    fn parameter_padding_aligns_to_pointer() {
        let align = std::mem::size_of::<usize>() as i32;
        assert_eq!(parameter_size_pad(0), 0);
        assert_eq!(parameter_size_pad(1), align);
        assert_eq!(parameter_size_pad(align), align);
        assert_eq!(parameter_size_pad(align + 1), align * 2);
    }

    #[test]
    fn array_iterator_skips_and_looks_up() {
        let items = [1, 2, 3, 4];
        let mut iter = ArrayIterator::begin(&items, Some(|v: &i32| v % 2 == 0));
        assert_eq!(iter.get(), Some(&1));
        iter.next();
        assert_eq!(iter.get(), Some(&3));
        iter.next();
        assert!(!iter.valid());
        assert_eq!(array_lookup_int(&items, 2), Some(&3));
        assert_eq!(array_lookup_int(&items, -1), None);
        assert_eq!(listbase_lookup_int(&items, 9), None);
    }

    #[test]
    fn def_state_lookups() {
        let mut def = BlenderDefRna::new();
        assert!(def.verify && def.animate && !def.error);
        let mut srna = StructDefRna { identifier: "Image".into(), ..Default::default() };
        srna.cont.properties.push(PropertyDefRna {
            dnaname: "source".into(),
            ..Default::default()
        });
        srna.functions.push(FunctionDefRna {
            call: "rna_UDIMTile_new".into(),
            ..Default::default()
        });
        def.structs.push(srna);
        assert!(def.find_struct_property_def("Image", "source").is_some());
        assert!(def.find_function_def("Image", "rna_UDIMTile_new").is_some());
        assert!(def.find_struct_def("Missing").is_none());
        assert_eq!(typeof_range("unsigned char"), Some((0.0, 255.0)));
        assert!(struct_override_type_matches(Some("Light"), Some("Light")));
        assert!(!struct_override_type_matches(Some("Light"), None));
        assert_eq!(RNA_MAGIC, -1);
    }
}

//! Generate RST API documentation from bpy/RNA introspection for Sphinx.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/sphinx_doc_gen.py";
pub const ORIGINAL_LINES: u32 = 3790;
pub const STATUS: &str = "written-partial: bpy/_rna_info introspection, sphinx subprocess and monkey-patch/setup execution (args, tables, RST writers and orchestration logic written)";
pub const EXTRA_SOURCE_FILES: &[&str] = &["../../../scripts/templates_py/bmesh_simple.py", "../../../scripts/templates_py/Gizmo/operator.py", "../../../scripts/templates_py/Gizmo/operator_target.py", "../../../scripts/templates_py/Gizmo/simple_3d.py", "../../../scripts/templates_py/Operator/simple.py", "../../../scripts/templates_py/UI/panel_simple.py", "../../../scripts/templates_py/UI/previews_custom_icon.py", "../examples/bmesh.ops.1.py", "../examples/bpy.app.translations.0.py"];
pub const INFO_DOCS: &[(&str, &str)] = &[("info_quickstart.rst", "New to Blender or scripting and want to get your feet wet?"), ("info_overview.rst", "A more complete explanation of Python integration."), ("info_api_reference.rst", "Examples of how to use the API reference docs."), ("info_best_practice.rst", "Conventions to follow for writing good scripts."), ("info_tips_and_tricks.rst", "Hints to help you while writing scripts for Blender."), ("info_gotcha.rst", "Some of the problems you may encounter when writing scripts."), ("info_advanced.rst", "Topics which may not be required for typical usage."), ("change_log.rst", "List of changes since last Blender release"), ("info_contributing.rst", "Guide for contributing to Blender's Python API documentation.")];
pub const INFO_DOCS_OTHER: &[&str] = &["info_advanced_blender_as_bpy.rst", "info_gotchas_crashes.rst", "info_gotchas_threading.rst", "info_gotchas_internal_data_and_python_objects.rst", "info_gotchas_operators.rst", "info_gotchas_meshes.rst", "info_gotchas_armatures_and_bones.rst", "info_gotchas_file_paths_and_encoding.rst"];
/// bmesh.types grouping: (heading-or-name, heading-char-or-empty).
pub const MODULE_GROUPING_BMESH_TYPES: &[(&str, &str)] = &[("Base Mesh Type", "-"), ("BMesh", ""), ("Mesh Elements", "-"), ("BMVert", ""), ("BMEdge", ""), ("BMFace", ""), ("BMLoop", ""), ("Sequence Accessors", "-"), ("BMElemSeq", ""), ("BMVertSeq", ""), ("BMEdgeSeq", ""), ("BMFaceSeq", ""), ("BMLoopSeq", ""), ("BMIter", ""), ("Selection History", "-"), ("BMEditSelSeq", ""), ("BMEditSelIter", ""), ("Custom-Data Layer Access", "-"), ("BMLayerAccessVert", ""), ("BMLayerAccessEdge", ""), ("BMLayerAccessFace", ""), ("BMLayerAccessLoop", ""), ("BMLayerCollection", ""), ("BMLayerItem", ""), ("Custom-Data Layer Types", "-"), ("BMLoopUV", ""), ("BMVertSkin", ""), ("BMDeformVert", "")];
pub const PARTIAL_EXCLUDE_MODULES: &[&str] = &["aud", "blf", "blf.types", "bl_math", "imbuf", "imbuf.types", "bmesh", "bmesh.ops", "bmesh.types", "bmesh.utils", "bmesh.geometry", "bpy.app", "bpy.app.handlers", "bpy.app.icons", "bpy.app.timers", "bpy.app.translations", "bpy.context", "bpy.data", "bpy.ops", "bpy.path", "bpy.props", "bpy.types", "bpy.utils", "bpy.utils.previews", "bpy.utils.units", "bpy_extras", "gpu", "gpu.types", "gpu.matrix", "gpu.select", "gpu.shader", "gpu.state", "gpu.texture", "gpu.platform", "gpu.capabilities", "gpu.compute", "gpu_extras", "idprop", "idprop.types", "mathutils", "mathutils.bvhtree", "mathutils.geometry", "mathutils.interpolate", "mathutils.kdtree", "mathutils.noise", "freestyle", "freestyle.chainingiterators", "freestyle.functions", "freestyle.predicates", "freestyle.shaders", "freestyle.types", "freestyle.utils"];
#[derive(Clone, Copy, Debug, PartialEq)] pub struct DunderParam { pub name: &'static str, pub type_str: &'static str, pub description: &'static str }
#[derive(Clone, Copy, Debug, PartialEq)] pub struct DunderInfo { pub name: &'static str, pub signature: &'static str, pub params: &'static [DunderParam], pub return_type: &'static str }
pub const DUNDER_METHODS: &[DunderInfo] = &[DunderInfo { name: "__add__", signature: "(other)", params: &[DunderParam { name: "other", type_str: "Self", description: "The other operand." }], return_type: "self" }, DunderInfo { name: "__radd__", signature: "(other)", params: &[DunderParam { name: "other", type_str: "Self", description: "The other operand." }], return_type: "self" }, DunderInfo { name: "__sub__", signature: "(other)", params: &[DunderParam { name: "other", type_str: "Self", description: "The other operand." }], return_type: "self" }, DunderInfo { name: "__rsub__", signature: "(other)", params: &[DunderParam { name: "other", type_str: "Self", description: "The other operand." }], return_type: "self" }, DunderInfo { name: "__mul__", signature: "(other)", params: &[DunderParam { name: "other", type_str: "Self", description: "The other operand." }], return_type: "self" }, DunderInfo { name: "__rmul__", signature: "(other)", params: &[DunderParam { name: "other", type_str: "Self", description: "The other operand." }], return_type: "self" }, DunderInfo { name: "__truediv__", signature: "(other)", params: &[DunderParam { name: "other", type_str: "Self", description: "The other operand." }], return_type: "self" }, DunderInfo { name: "__rtruediv__", signature: "(other)", params: &[DunderParam { name: "other", type_str: "Self", description: "The other operand." }], return_type: "self" }, DunderInfo { name: "__matmul__", signature: "(other)", params: &[DunderParam { name: "other", type_str: "Self", description: "The other operand." }], return_type: "self" }, DunderInfo { name: "__rmatmul__", signature: "(other)", params: &[DunderParam { name: "other", type_str: "Self", description: "The other operand." }], return_type: "self" }, DunderInfo { name: "__neg__", signature: "()", params: &[], return_type: "self" }, DunderInfo { name: "__pos__", signature: "()", params: &[], return_type: "self" }, DunderInfo { name: "__invert__", signature: "()", params: &[], return_type: "self" }, DunderInfo { name: "__iadd__", signature: "(other)", params: &[DunderParam { name: "other", type_str: "Self", description: "The other operand." }], return_type: "self" }, DunderInfo { name: "__isub__", signature: "(other)", params: &[DunderParam { name: "other", type_str: "Self", description: "The other operand." }], return_type: "self" }, DunderInfo { name: "__imul__", signature: "(other)", params: &[DunderParam { name: "other", type_str: "Self", description: "The other operand." }], return_type: "self" }, DunderInfo { name: "__itruediv__", signature: "(other)", params: &[DunderParam { name: "other", type_str: "Self", description: "The other operand." }], return_type: "self" }, DunderInfo { name: "__imatmul__", signature: "(other)", params: &[DunderParam { name: "other", type_str: "Self", description: "The other operand." }], return_type: "self" }, DunderInfo { name: "__eq__", signature: "(other)", params: &[DunderParam { name: "other", type_str: "object", description: "The other operand." }], return_type: "bool" }, DunderInfo { name: "__ne__", signature: "(other)", params: &[DunderParam { name: "other", type_str: "object", description: "The other operand." }], return_type: "bool" }, DunderInfo { name: "__lt__", signature: "(other)", params: &[DunderParam { name: "other", type_str: "Self", description: "The other operand." }], return_type: "bool" }, DunderInfo { name: "__le__", signature: "(other)", params: &[DunderParam { name: "other", type_str: "Self", description: "The other operand." }], return_type: "bool" }, DunderInfo { name: "__gt__", signature: "(other)", params: &[DunderParam { name: "other", type_str: "Self", description: "The other operand." }], return_type: "bool" }, DunderInfo { name: "__ge__", signature: "(other)", params: &[DunderParam { name: "other", type_str: "Self", description: "The other operand." }], return_type: "bool" }, DunderInfo { name: "__hash__", signature: "()", params: &[], return_type: "int" }, DunderInfo { name: "__len__", signature: "()", params: &[], return_type: "int" }, DunderInfo { name: "__getitem__", signature: "(key)", params: &[DunderParam { name: "key", type_str: "int", description: "Index or key." }], return_type: "float" }, DunderInfo { name: "__setitem__", signature: "(key, value)", params: &[DunderParam { name: "key", type_str: "int", description: "Index or key." }, DunderParam { name: "value", type_str: "object", description: "Value to assign." }], return_type: "" }, DunderInfo { name: "__contains__", signature: "(item)", params: &[DunderParam { name: "item", type_str: "object", description: "Item to test for membership." }], return_type: "bool" }, DunderInfo { name: "__repr__", signature: "()", params: &[], return_type: "str" }, DunderInfo { name: "__str__", signature: "()", params: &[], return_type: "str" }, DunderInfo { name: "__iter__", signature: "()", params: &[], return_type: "self" }, DunderInfo { name: "__next__", signature: "()", params: &[], return_type: "Any" }, DunderInfo { name: "__enter__", signature: "()", params: &[], return_type: "self" }, DunderInfo { name: "__exit__", signature: "(exc_type, exc_value, traceback)", params: &[DunderParam { name: "exc_type", type_str: "type | None", description: "Exception type, or ``None``." }, DunderParam { name: "exc_value", type_str: "BaseException | None", description: "Exception instance, or ``None``." }, DunderParam { name: "traceback", type_str: "BaseException | None", description: "Traceback object, or ``None``." }], return_type: "bool" }];
/// CLASS_OVERRIDES flattened: (module, class, kind, dunder, value); kind is
/// excluded | return_type | overload | param.
pub const CLASS_OVERRIDES: &[(&str, &str, &str, &str, &str)] = &[("mathutils", "Matrix", "return_type", "__getitem__", ":class:`Vector`"), ("mathutils", "Matrix", "overload", "__mul__", ":class:`Matrix` -> :class:`Matrix`"), ("mathutils", "Matrix", "overload", "__mul__", "float -> :class:`Matrix`"), ("mathutils", "Matrix", "overload", "__imul__", ":class:`Matrix` -> :class:`Matrix`"), ("mathutils", "Matrix", "overload", "__imul__", "float -> :class:`Matrix`"), ("mathutils", "Matrix", "param", "__rmul__", "other: float"), ("mathutils", "Matrix", "overload", "__matmul__", ":class:`Matrix` -> :class:`Matrix`"), ("mathutils", "Matrix", "overload", "__matmul__", ":class:`Vector` -> :class:`Vector`"), ("mathutils", "Matrix", "excluded", "__lt__", ""), ("mathutils", "Matrix", "excluded", "__le__", ""), ("mathutils", "Matrix", "excluded", "__gt__", ""), ("mathutils", "Matrix", "excluded", "__ge__", ""), ("mathutils", "Matrix", "excluded", "__radd__", ""), ("mathutils", "Matrix", "excluded", "__rsub__", ""), ("mathutils", "Matrix", "excluded", "__rmatmul__", ""), ("mathutils", "Color", "param", "__mul__", "other: float"), ("mathutils", "Color", "param", "__imul__", "other: float"), ("mathutils", "Color", "param", "__rmul__", "other: float"), ("mathutils", "Color", "param", "__truediv__", "other: float"), ("mathutils", "Color", "param", "__itruediv__", "other: float"), ("mathutils", "Color", "excluded", "__lt__", ""), ("mathutils", "Color", "excluded", "__le__", ""), ("mathutils", "Color", "excluded", "__gt__", ""), ("mathutils", "Color", "excluded", "__ge__", ""), ("mathutils", "Color", "excluded", "__radd__", ""), ("mathutils", "Color", "excluded", "__rsub__", ""), ("mathutils", "Color", "excluded", "__rtruediv__", ""), ("mathutils", "Euler", "excluded", "__lt__", ""), ("mathutils", "Euler", "excluded", "__le__", ""), ("mathutils", "Euler", "excluded", "__gt__", ""), ("mathutils", "Euler", "excluded", "__ge__", ""), ("mathutils", "Vector", "overload", "__mul__", ":class:`Vector` -> :class:`Vector`"), ("mathutils", "Vector", "overload", "__mul__", "float -> :class:`Vector`"), ("mathutils", "Vector", "overload", "__imul__", ":class:`Vector` -> :class:`Vector`"), ("mathutils", "Vector", "overload", "__imul__", "float -> :class:`Vector`"), ("mathutils", "Vector", "param", "__rmul__", "other: float"), ("mathutils", "Vector", "param", "__truediv__", "other: float"), ("mathutils", "Vector", "param", "__itruediv__", "other: float"), ("mathutils", "Vector", "overload", "__matmul__", ":class:`Vector` -> float"), ("mathutils", "Vector", "overload", "__matmul__", ":class:`Matrix` -> :class:`Vector`"), ("mathutils", "Vector", "excluded", "__radd__", ""), ("mathutils", "Vector", "excluded", "__rsub__", ""), ("mathutils", "Vector", "excluded", "__rtruediv__", ""), ("mathutils", "Vector", "excluded", "__rmatmul__", ""), ("mathutils", "Vector", "excluded", "__imatmul__", ""), ("mathutils", "Quaternion", "overload", "__mul__", ":class:`Quaternion` -> :class:`Quaternion`"), ("mathutils", "Quaternion", "overload", "__mul__", "float -> :class:`Quaternion`"), ("mathutils", "Quaternion", "overload", "__imul__", ":class:`Quaternion` -> :class:`Quaternion`"), ("mathutils", "Quaternion", "overload", "__imul__", "float -> :class:`Quaternion`"), ("mathutils", "Quaternion", "param", "__rmul__", "other: float"), ("mathutils", "Quaternion", "overload", "__matmul__", ":class:`Quaternion` -> :class:`Quaternion`"), ("mathutils", "Quaternion", "overload", "__matmul__", ":class:`Vector` -> :class:`Vector`"), ("mathutils", "Quaternion", "excluded", "__lt__", ""), ("mathutils", "Quaternion", "excluded", "__le__", ""), ("mathutils", "Quaternion", "excluded", "__gt__", ""), ("mathutils", "Quaternion", "excluded", "__ge__", ""), ("mathutils", "Quaternion", "excluded", "__radd__", ""), ("mathutils", "Quaternion", "excluded", "__rsub__", ""), ("mathutils", "Quaternion", "excluded", "__rmatmul__", ""), ("bpy.types", "bpy_prop_collection", "return_type", "__getitem__", ":class:`bpy_struct`"), ("bpy.types", "bpy_prop_collection", "return_type", "__iter__", "typing.Iterator[:class:`bpy_struct`]"), ("idprop.types", "IDPropertyArray", "overload", "__getitem__", "int -> float | int | bool"), ("idprop.types", "IDPropertyArray", "overload", "__getitem__", "slice -> list[float] | list[int] | list[bool]"), ("idprop.types", "IDPropertyArray", "param", "__setitem__", "key: int"), ("idprop.types", "IDPropertyArray", "param", "__setitem__", "value: float | int | bool"), ("idprop.types", "IDPropertyGroup", "param", "__getitem__", "key: str"), ("idprop.types", "IDPropertyGroup", "return_type", "__getitem__", "Any"), ("idprop.types", "IDPropertyGroup", "param", "__setitem__", "key: str"), ("idprop.types", "IDPropertyGroup", "param", "__setitem__", "value: Any"), ("idprop.types", "IDPropertyGroup", "return_type", "__iter__", ":class:`IDPropertyGroupIterKeys`"), ("idprop.types", "IDPropertyGroupIterKeys", "return_type", "__next__", "str"), ("idprop.types", "IDPropertyGroupIterKeys", "excluded", "__lt__", ""), ("idprop.types", "IDPropertyGroupIterKeys", "excluded", "__le__", ""), ("idprop.types", "IDPropertyGroupIterKeys", "excluded", "__gt__", ""), ("idprop.types", "IDPropertyGroupIterKeys", "excluded", "__ge__", ""), ("idprop.types", "IDPropertyGroupIterValues", "return_type", "__next__", "Any"), ("idprop.types", "IDPropertyGroupIterValues", "excluded", "__lt__", ""), ("idprop.types", "IDPropertyGroupIterValues", "excluded", "__le__", ""), ("idprop.types", "IDPropertyGroupIterValues", "excluded", "__gt__", ""), ("idprop.types", "IDPropertyGroupIterValues", "excluded", "__ge__", ""), ("idprop.types", "IDPropertyGroupIterItems", "return_type", "__next__", "tuple[str, Any]"), ("idprop.types", "IDPropertyGroupIterItems", "excluded", "__lt__", ""), ("idprop.types", "IDPropertyGroupIterItems", "excluded", "__le__", ""), ("idprop.types", "IDPropertyGroupIterItems", "excluded", "__gt__", ""), ("idprop.types", "IDPropertyGroupIterItems", "excluded", "__ge__", ""), ("idprop.types", "IDPropertyGroupViewKeys", "return_type", "__iter__", ":class:`IDPropertyGroupIterKeys`"), ("idprop.types", "IDPropertyGroupViewKeys", "excluded", "__lt__", ""), ("idprop.types", "IDPropertyGroupViewKeys", "excluded", "__le__", ""), ("idprop.types", "IDPropertyGroupViewKeys", "excluded", "__gt__", ""), ("idprop.types", "IDPropertyGroupViewKeys", "excluded", "__ge__", ""), ("idprop.types", "IDPropertyGroupViewValues", "return_type", "__iter__", ":class:`IDPropertyGroupIterValues`"), ("idprop.types", "IDPropertyGroupViewValues", "excluded", "__lt__", ""), ("idprop.types", "IDPropertyGroupViewValues", "excluded", "__le__", ""), ("idprop.types", "IDPropertyGroupViewValues", "excluded", "__gt__", ""), ("idprop.types", "IDPropertyGroupViewValues", "excluded", "__ge__", ""), ("idprop.types", "IDPropertyGroupViewItems", "return_type", "__iter__", ":class:`IDPropertyGroupIterItems`"), ("idprop.types", "IDPropertyGroupViewItems", "excluded", "__lt__", ""), ("idprop.types", "IDPropertyGroupViewItems", "excluded", "__le__", ""), ("idprop.types", "IDPropertyGroupViewItems", "excluded", "__gt__", ""), ("idprop.types", "IDPropertyGroupViewItems", "excluded", "__ge__", ""), ("bmesh.types", "BMElemSeq", "return_type", "__getitem__", ":class:`BMVert` | :class:`BMEdge` | :class:`BMFace`"), ("bmesh.types", "BMVertSeq", "return_type", "__getitem__", ":class:`BMVert`"), ("bmesh.types", "BMEdgeSeq", "return_type", "__getitem__", ":class:`BMEdge`"), ("bmesh.types", "BMFaceSeq", "return_type", "__getitem__", ":class:`BMFace`"), ("bmesh.types", "BMEditSelSeq", "return_type", "__getitem__", ":class:`BMVert` | :class:`BMEdge` | :class:`BMFace`"), ("bmesh.types", "BMLayerCollection", "return_type", "__getitem__", ":class:`BMLayerItem`")];
/// bpy.context member types: (member, [(type, is_list)]).
pub const CONTEXT_TYPE_MAP: &[(&str, &[(&str, bool)])] = &[("active_action", &[("Action", false)]), ("active_annotation_layer", &[("AnnotationLayer", false)]), ("active_bone", &[("EditBone", false), ("Bone", false)]), ("active_file", &[("FileSelectEntry", false)]), ("active_node", &[("Node", false)]), ("active_object", &[("Object", false)]), ("active_operator", &[("Operator", false)]), ("active_pose_bone", &[("PoseBone", false)]), ("active_strip", &[("Strip", false)]), ("active_editable_fcurve", &[("FCurve", false)]), ("active_nla_strip", &[("NlaStrip", false)]), ("active_nla_track", &[("NlaTrack", false)]), ("annotation_data", &[("GreasePencil", false)]), ("annotation_data_owner", &[("ID", false)]), ("armature", &[("Armature", false)]), ("asset", &[("AssetRepresentation", false)]), ("asset_library_reference", &[("AssetLibraryReference", false)]), ("bone", &[("Bone", false)]), ("brush", &[("Brush", false)]), ("camera", &[("Camera", false)]), ("cloth", &[("ClothModifier", false)]), ("collection", &[("LayerCollection", false)]), ("collision", &[("CollisionModifier", false)]), ("curve", &[("Curve", false)]), ("dynamic_override", &[("DynamicOverride", false)]), ("dynamic_paint", &[("DynamicPaintModifier", false)]), ("edit_bone", &[("EditBone", false)]), ("edit_image", &[("Image", false)]), ("edit_mask", &[("Mask", false)]), ("edit_movieclip", &[("MovieClip", false)]), ("edit_object", &[("Object", false)]), ("edit_text", &[("Text", false)]), ("editable_bones", &[("EditBone", true)]), ("editable_objects", &[("Object", true)]), ("editable_fcurves", &[("FCurve", true)]), ("fluid", &[("FluidModifier", false)]), ("gpencil", &[("GreasePencil", false)]), ("grease_pencil", &[("GreasePencil", false)]), ("curves", &[("Curves", false)]), ("id", &[("ID", false)]), ("image_paint_object", &[("Object", false)]), ("lattice", &[("Lattice", false)]), ("light", &[("Light", false)]), ("lightprobe", &[("LightProbe", false)]), ("line_style", &[("FreestyleLineStyle", false)]), ("markers", &[("TimelineMarker", true)]), ("material", &[("Material", false)]), ("material_slot", &[("MaterialSlot", false)]), ("mesh", &[("Mesh", false)]), ("meta_ball", &[("MetaBall", false)]), ("object", &[("Object", false)]), ("objects_in_mode", &[("Object", true)]), ("objects_in_mode_unique_data", &[("Object", true)]), ("particle_edit_object", &[("Object", false)]), ("particle_settings", &[("ParticleSettings", false)]), ("particle_system", &[("ParticleSystem", false)]), ("particle_system_editable", &[("ParticleSystem", false)]), ("pointcloud", &[("PointCloud", false)]), ("pose_bone", &[("PoseBone", false)]), ("pose_object", &[("Object", false)]), ("property", &[("AnyType", false), ("str", false), ("int", false)]), ("scene", &[("Scene", false)]), ("sculpt_object", &[("Object", false)]), ("selectable_objects", &[("Object", true)]), ("selected_assets", &[("AssetRepresentation", true)]), ("selected_bones", &[("EditBone", true)]), ("selected_editable_actions", &[("Action", true)]), ("selected_editable_bones", &[("EditBone", true)]), ("selected_editable_fcurves", &[("FCurve", true)]), ("selected_editable_keyframes", &[("Keyframe", true)]), ("selected_editable_objects", &[("Object", true)]), ("selected_editable_strips", &[("Strip", true)]), ("selected_files", &[("FileSelectEntry", true)]), ("selected_ids", &[("ID", true)]), ("selected_nla_strips", &[("NlaStrip", true)]), ("selected_markers", &[("TimelineMarker", true)]), ("selected_movieclip_tracks", &[("MovieTrackingTrack", true)]), ("selected_nodes", &[("Node", true)]), ("selected_objects", &[("Object", true)]), ("selected_pose_bones", &[("PoseBone", true)]), ("selected_pose_bones_from_active_object", &[("PoseBone", true)]), ("selected_strips", &[("Strip", true)]), ("selected_visible_actions", &[("Action", true)]), ("selected_visible_fcurves", &[("FCurve", true)]), ("sequencer_scene", &[("Scene", false)]), ("strips", &[("Strip", true)]), ("strip", &[("Strip", false)]), ("strip_modifier", &[("StripModifier", false)]), ("soft_body", &[("SoftBodyModifier", false)]), ("speaker", &[("Speaker", false)]), ("texture", &[("Texture", false)]), ("texture_node", &[("Node", false)]), ("texture_slot", &[("TextureSlot", false)]), ("texture_user", &[("ID", false)]), ("texture_user_property", &[("Property", false)]), ("tool_settings", &[("ToolSettings", false)]), ("ui_list", &[("UIList", false)]), ("vertex_paint_object", &[("Object", false)]), ("view_layer", &[("ViewLayer", false)]), ("visible_bones", &[("EditBone", true)]), ("visible_objects", &[("Object", true)]), ("visible_pose_bones", &[("PoseBone", true)]), ("visible_fcurves", &[("FCurve", true)]), ("weight_paint_object", &[("Object", false)]), ("volume", &[("Volume", false)]), ("world", &[("World", false)])];

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
pub const ALL: &[&str] = &["main"];
pub const USE_ONLY_BUILTIN_RNA_TYPES: bool = true;
pub const USE_SHARED_RNA_ENUM_ITEMS_STATIC: bool = true;
pub const USE_RNA_TYPES_WITH_CUSTOM_PROPERTY_INDEX: bool = true;
pub const USE_STUB_GEN: bool = true;
pub const USE_INFO_DOCS_FANCY_INDEX: bool = true;
pub const USE_PYCAPI_TYPES: bool = true;
pub const PRIMITIVE_TYPE_NAMES: &[&str] = &["bool", "bytearray", "bytes", "dict", "float",
    "int", "list", "set", "str", "tuple"];
pub const RNA_EXCLUDE: &[(&str, &[&str])] = &[("PreferencesSystem", &["language"])];
pub const RST_NOINDEX_ATTR: &[(&str, &str, &str)] = &[("bpy.types", "RenderEngine", "render")];
pub const PRIVATE_ATTR_INCLUDE: &[(&str, &[&str])] = &[("bpy.props", &["_PropertyDeferred"])];
pub const BPY_TYPES_CORE_CAPI: &[&str] = &["bpy_struct", "bpy_prop", "bpy_prop_array",
    "bpy_prop_collection", "bpy_prop_collection_idprop", "bpy_func", "bpy_struct_meta_idprop"];
pub const BPY_PROP_COLLECTION_ID: &str = ":class:`bpy_prop_collection`";
#[derive(Clone, Debug, Default, PartialEq)] pub struct State { pub error_count: usize,
    pub example_set_used: BTreeSet<String> }
impl State { pub fn reset(&mut self) { self.error_count = 0; self.example_set_used.clear(); }
    pub fn unused_examples(&self, example_set: &BTreeSet<String>) -> Vec<String> {
        example_set.difference(&self.example_set_used).cloned().collect() } }
#[derive(Clone, Debug, Default, PartialEq)] pub struct Args { pub partial: String,
    pub full_rebuild: bool, pub bpy: bool, pub changelog: bool,
    pub api_dump_index_path: Option<String>, pub output_dir: Option<String>,
    pub sphinx_build: bool, pub sphinx_build_pdf: bool, pub pack_reference: bool, pub log: bool }
pub fn handle_args(argv: &[&str]) -> Result<Args, String> { let mut args = Args::default();
    let mut i = 0; while i < argv.len() { let arg = argv[i];
        let (flag, inline) = match arg.split_once('=') { Some((f, v)) => (f, Some(v.to_string())),
            None => (arg, None) };
        let mut take = |i: &mut usize| -> Result<String, String> { match &inline {
            Some(v) => Ok(v.clone()), None => { *i += 1;
                argv.get(*i).map(|s| s.to_string()).ok_or_else(|| format!("{} needs a value", flag)) } } };
        match flag { "-p" | "--partial" => args.partial = take(&mut i)?,
            "-f" | "--fullrebuild" => args.full_rebuild = true,
            "-b" | "--bpy" => args.bpy = true,
            "--api-changelog-generate" => args.changelog = true,
            "--api-dump-index-path" => args.api_dump_index_path = Some(take(&mut i)?),
            "-o" | "--output" => args.output_dir = Some(take(&mut i)?),
            "-B" | "--sphinx-build" => args.sphinx_build = true,
            "-P" | "--sphinx-build-pdf" => args.sphinx_build_pdf = true,
            "-R" | "--pack-reference" => args.pack_reference = true,
            "-l" | "--log" => args.log = true,
            other => return Err(format!("unrecognized arguments: {}", other)) } i += 1; }
    Ok(args) }
pub fn fnmatch_case(name: &str, pattern: &str) -> bool { // fnmatch with * and ?
    fn inner(n: &[char], p: &[char]) -> bool { match p.first() { None => n.is_empty(),
        Some('*') => (0..=n.len()).any(|k| inner(&n[k..], &p[1..])),
        Some('?') => !n.is_empty() && inner(&n[1..], &p[1..]),
        Some(c) => n.first() == Some(c) && inner(&n[1..], &p[1..]) } }
    inner(&name.chars().collect::<Vec<_>>(), &pattern.chars().collect::<Vec<_>>()) }
#[derive(Clone, Debug, PartialEq)] pub struct Global { pub args: Args,
    pub exclude_modules: BTreeSet<String>, pub filter_bpy_ops: Option<Vec<String>>,
    pub filter_bpy_types: Option<Vec<String>>, pub exclude_info_docs: bool,
    pub blender_version_dots: String, pub blender_version_path: String,
    pub output_base_name: String, pub output_filename_pdf: String, pub output_filename_zip: String,
    pub sphinx_in: PathBuf, pub sphinx_in_tmp: PathBuf, pub sphinx_out: PathBuf,
    pub sphinx_out_pdf: Option<PathBuf>, pub sphinx_build_cmd: Vec<String>,
    pub sphinx_build_pdf_cmd: Vec<String>, pub sphinx_make_pdf_cmd: Vec<String> }
/// global_create: partial filtering plus derived paths/commands. Blender
/// version and aud/freestyle availability are supplied (bpy import omitted).
pub fn global_create(args: Args, script_dir: &Path, version: (u32, u32),
        has_aud: bool, has_freestyle: bool) -> Global {
    let output_dir = args.output_dir.as_ref().map(PathBuf::from)
        .unwrap_or_else(|| script_dir.to_path_buf());
    let (mut exclude, filter_ops, filter_types, exclude_info);
    if args.partial.is_empty() { exclude = Vec::new(); filter_ops = None;
        filter_types = None; exclude_info = false; }
    else { exclude = PARTIAL_EXCLUDE_MODULES.iter().map(|s| s.to_string())
            .filter(|m| !fnmatch_case(m, &args.partial)).collect();
        let ops: Vec<String> = args.partial.split(':')
            .filter_map(|m| m.strip_prefix("bpy.ops.").map(|s| s.to_string())).collect();
        if !ops.is_empty() { exclude.retain(|m| m != "bpy.ops"); }
        let types: Vec<String> = args.partial.split(':')
            .filter_map(|m| m.strip_prefix("bpy.types.").map(|s| s.to_string())).collect();
        if !types.is_empty() { exclude.retain(|m| m != "bpy.types"); }
        filter_ops = Some(ops); filter_types = Some(types);
        exclude_info = !fnmatch_case("info", &args.partial); }
    if !has_aud { exclude.push("aud".into()); }
    if !has_freestyle { exclude.extend(["freestyle", "freestyle.chainingiterators",
        "freestyle.functions", "freestyle.predicates", "freestyle.shaders",
        "freestyle.types", "freestyle.utils"].iter().map(|s| s.to_string())); }
    let version_dots = format!("{}.{}", version.0, version.1);
    let version_path = format!("{}_{}", version.0, version.1);
    let output_base_name = format!("blender_python_reference_{}", version_path);
    let sphinx_in = output_dir.join("sphinx-in");
    let sphinx_out = output_dir.join("sphinx-out");
    let sphinx_out_pdf = if args.sphinx_build_pdf { Some(output_dir.join("sphinx-out_pdf")) } else { None };
    let path_str = |p: &Path| p.to_string_lossy().into_owned();
    let build_cmd = if args.sphinx_build { let mut cmd = vec!["sphinx-build".to_string()];
            if args.log { cmd.push("-w".into());
                cmd.push(path_str(&output_dir.join(".sphinx-build.log"))); }
            cmd.push(path_str(&sphinx_in)); cmd.push(path_str(&sphinx_out)); cmd } else { Vec::new() };
    let build_pdf_cmd = if args.sphinx_build_pdf { let mut cmd =
            vec!["sphinx-build".to_string(), "-b".into(), "latex".into()];
            if args.log { cmd.push("-w".into());
                cmd.push(path_str(&output_dir.join(".sphinx-build_pdf.log"))); }
            cmd.push(path_str(&sphinx_in));
            cmd.push(path_str(sphinx_out_pdf.as_ref().unwrap())); cmd } else { Vec::new() };
    let make_pdf_cmd = if args.sphinx_build_pdf { vec!["make".into(), "-C".into(),
        path_str(sphinx_out_pdf.as_ref().unwrap())] } else { Vec::new() };
    Global { output_filename_pdf: format!("{}.pdf", output_base_name),
        output_filename_zip: format!("{}.zip", output_base_name),
        sphinx_in_tmp: output_dir.join("sphinx-in-tmp"),
        exclude_modules: exclude.into_iter().collect(), filter_bpy_ops: filter_ops,
        filter_bpy_types: filter_types, exclude_info_docs: exclude_info,
        blender_version_dots: version_dots, blender_version_path: version_path,
        output_base_name, sphinx_in, sphinx_out, sphinx_out_pdf,
        sphinx_build_cmd: build_cmd, sphinx_build_pdf_cmd: build_pdf_cmd,
        sphinx_make_pdf_cmd: make_pdf_cmd, args } }
pub fn is_attr_private(module_name: &str, attribute: &str) -> bool {
    if !attribute.starts_with('_') { return false; }
    match PRIVATE_ATTR_INCLUDE.iter().find(|(m, _)| *m == module_name) {
        None => true, Some((_, included)) => !included.contains(&attribute) } }
pub fn escape_rst(text: &str) -> String { text.chars().map(|c| match c {
    '`' => "\\`".to_string(), '|' => "\\|".into(), '*' => "\\*".into(),
    '\\' => "\\\\".into(), other => other.to_string() }).collect() }
pub fn is_struct_seq(is_tuple: bool, is_exact_tuple: bool, has_n_fields: bool) -> bool {
    is_tuple && !is_exact_tuple && has_n_fields }
pub fn undocumented_message() -> &'static str {
    "Undocumented, consider `contributing <https://developer.blender.org/>`__." }
/// example_extract_docstring over file contents.
pub fn example_extract_docstring(contents: &str) -> (String, usize, bool) {
    let mut lines = contents.lines();
    match lines.next() { Some(first) if first.starts_with("\"\"\"") => {}
        _ => return (String::new(), 0, true) }
    let mut line_no = 1usize; let mut text = Vec::new();
    for line in lines.by_ref() { line_no += 1;
        if line.starts_with("\"\"\"") { break; } text.push(line.trim_end()); }
    line_no += 1; let mut has_content = false;
    for line in lines { if !line.trim().is_empty() { has_content = true; break; } line_no += 1; }
    (text.join("\n").trim_end_matches('\n').to_string(), line_no, has_content) }
pub fn title_string(text: &str, heading_char: char, double: bool) -> String {
    let filler: String = std::iter::repeat(heading_char).take(text.len()).collect();
    if double { format!("{}\n{}\n{}\n\n", filler, text, filler) }
    else { format!("{}\n{}\n\n", text, filler) } }
/// write_example_ref: numbered examples .0, .1, ... (starting at 0 or 1).
pub fn example_ids(example_id: &str, example_set: &BTreeSet<String>) -> Vec<String> {
    let mut ids = Vec::new(); let mut i = 0;
    loop { let numbered = format!("{}.{}", example_id, i);
        if example_set.contains(&numbered) { ids.push(numbered); }
        else if i > 0 { break; } i += 1; } ids }
pub fn write_example_ref_impl(ident: &str, example_id: &str, ext: &str,
        contents: &str, state: &mut State) -> String {
    let filepath = format!("../examples/{}.{}", example_id, ext);
    let (text, line_no, has_content) = example_extract_docstring(contents);
    let mut out = String::new();
    if !text.is_empty() { out.push('\n');
        for line in text.split('\n') { out.push_str(&format!("{}\n", format!("{}{}", ident, line).trim_end())); } }
    out.push('\n');
    if has_content { out.push_str(&format!("{}.. literalinclude:: {}\n", ident, filepath));
        if line_no > 0 { out.push_str(&format!("{}   :lines: {}-\n", ident, line_no)); }
        out.push('\n'); }
    state.example_set_used.insert(example_id.to_string()); out }
pub fn write_indented_lines(ident: &str, text: Option<&str>, strip: bool) -> String {
    let Some(text) = text else { return String::new() };
    let mut lines: Vec<&str> = text.split('\n').collect();
    while lines.first().map(|l| l.trim().is_empty()) == Some(true) { lines.remove(0); }
    while lines.last().map(|l| l.trim().is_empty()) == Some(true) { lines.pop(); }
    let mut out = String::new();
    if strip { let ident_strip = lines.iter().filter(|l| !l.trim().is_empty())
            .map(|l| l.len() - l.trim_start().len()).min().unwrap_or(0);
        for l in lines { let cut = ident_strip.min(l.len());
            out.push_str(&format!("{}{}\n", ident, &l[cut..])); } }
    else { for l in lines { out.push_str(&format!("{}{}\n", ident, l)); } } out }
pub fn repr_with_function_support(repr: &str, name: Option<&str>) -> String {
    if repr.starts_with('<') { if let Some(name) = name {
        if !name.is_empty() && name.chars().all(|c| c.is_alphanumeric() || c == '_')
            && !name.chars().next().unwrap().is_ascii_digit() { return name.to_string(); } } }
    repr.to_string() }
#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum FuncKind { Function, Method, ClassMethod, StaticMethod }
/// pyfunc2sphinx signature classification: strip self/cls, pick directive.
pub fn classify_pyfunc(arg_str: &str, is_class: bool, is_bound_method: bool)
        -> (FuncKind, String) {
    if !is_class { return (FuncKind::Function, arg_str.to_string()); }
    if arg_str.starts_with("(self, ") || arg_str == "(self)" {
        (FuncKind::Method, if arg_str == "(self)" { "()".into() }
            else { format!("({}", &arg_str[7..]) }) }
    else if arg_str.starts_with("(cls, ") {
        (FuncKind::ClassMethod, format!("({}", &arg_str[6..])) }
    else if is_bound_method { (FuncKind::ClassMethod, arg_str.to_string()) }
    else { (FuncKind::StaticMethod, arg_str.to_string()) } }
pub fn pyfunc2sphinx(ident: &str, identifier: &str, arg_str: &str, doc: Option<&str>,
        is_class: bool, is_bound_method: bool) -> String {
    let (kind, arg_str) = classify_pyfunc(arg_str, is_class, is_bound_method);
    let func_type = match kind { FuncKind::Function => "function", FuncKind::Method => "method",
        FuncKind::ClassMethod => "classmethod", FuncKind::StaticMethod => "staticmethod" };
    let mut out = String::new(); let mut ident_temp = ident.to_string();
    if doc.map(|d| d.starts_with(&format!(".. {}:: ", func_type))) != Some(true) {
        out.push_str(&format!("{}.. {}:: {}{}\n\n", ident, func_type, identifier, arg_str));
        ident_temp = format!("{}   ", ident); }
    if let Some(doc) = doc { if !doc.is_empty() {
        out.push_str(&write_indented_lines(&ident_temp, Some(doc), true)); out.push('\n'); } }
    out }
#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum DescriptorKind { GetSet, Member, Method, ClassMethod }
/// py_descr2sphinx; returns (rst, error_increment).
pub fn py_descr2sphinx(ident: &str, module_name: &str, identifier: &str,
        kind: DescriptorKind, doc: Option<&str>, is_class: bool) -> (String, usize) {
    if identifier.starts_with('_') { return (String::new(), 0); }
    let mut errors = 0;
    if kind == DescriptorKind::GetSet && module_name != "aud" && !module_name.starts_with("aud.") {
        match doc { None | Some("") => errors += 1,
            Some(d) if !d.contains(":type:") => errors += 1, _ => {} } }
    let doc = match doc { Some(d) if !d.is_empty() => d.to_string(),
        _ => undocumented_message().to_string() };
    let mut out = String::new();
    match kind { DescriptorKind::GetSet => {
            out.push_str(&format!("{}.. {}:: {}\n\n", ident,
                if is_class { "attribute" } else { "data" }, identifier));
            out.push_str(&write_indented_lines(&format!("{}   ", ident), Some(&doc), false)); }
        DescriptorKind::Member => { out.push_str(&format!("{}.. data:: {}\n\n", ident, identifier));
            out.push_str(&write_indented_lines(&format!("{}   ", ident), Some(&doc), false)); }
        DescriptorKind::Method | DescriptorKind::ClassMethod => {
            out.push_str(&write_indented_lines(ident, Some(&doc), false)); } }
    out.push('\n'); (out, errors) }
pub fn py_c_func2sphinx(ident: &str, identifier: &str, doc: Option<&str>) -> String {
    let mut out = String::new();
    match doc { Some(d) if !d.is_empty() => {
            out.push_str(&write_indented_lines(ident, Some(d), false)); out.push('\n'); }
        _ => { out.push_str(&format!("{}.. function:: {}()\n\n", ident, identifier));
            out.push_str(&format!("{}   {}", ident, undocumented_message())); } }
    out.push('\n'); out }
pub fn pyprop2sphinx(ident: &str, identifier: &str, has_setter: bool, doc: Option<&str>) -> String {
    let mut out = format!("{}.. {}:: {}\n\n", ident,
        if has_setter { "attribute" } else { "data" }, identifier);
    out.push_str(&write_indented_lines(&format!("{}   ", ident), doc, true));
    out.push('\n');
    if !has_setter { out.push_str(&format!("{}   (readonly)\n\n", ident)); } out }
/// Module grouping order: heading index, then position within the group.
pub fn module_grouping_sort_key(name: &str) -> (usize, usize) {
    let mut heading = 0usize;
    for (i, (entry, ch)) in MODULE_GROUPING_BMESH_TYPES.iter().enumerate() {
        if !ch.is_empty() { heading = i; }
        else if *entry == name { return (heading, i); } }
    (usize::MAX, usize::MAX) }
pub fn sort_grouped(names: &mut Vec<&str>) {
    names.sort_by_key(|n| (module_grouping_sort_key(n), *n)); }
/// merge_dunder_info: override fields win, missing fields inherit.
#[derive(Clone, Debug, Default, PartialEq)] pub struct DunderOverride { pub signature: Option<String>,
    pub return_type: Option<String>, pub overloads: Vec<(String, String)>,
    pub params: Vec<(String, String)> }
pub fn class_override(module: &str, class: &str, dunder: &str) -> DunderOverride {
    let mut out = DunderOverride::default();
    for (m, c, kind, name, value) in CLASS_OVERRIDES {
        if *m == module && *c == class && *name == dunder { match *kind {
            "return_type" => out.return_type = Some(value.to_string()),
            "overload" => { let (a, b) = value.split_once(" -> ").unwrap_or((value, ""));
                out.overloads.push((a.to_string(), b.to_string())); }
            "param" => { let (a, b) = value.split_once(": ").unwrap_or((value, ""));
                out.params.push((a.to_string(), b.to_string())); }
            _ => {} } } } out }
pub fn is_dunder_excluded(module: &str, class: &str, dunder: &str) -> bool {
    CLASS_OVERRIDES.iter().any(|(m, c, kind, name, _)| *m == module && *c == class
        && *kind == "excluded" && *name == dunder) }
/// write_dunder_methods for the dunders present in the class dict.
pub fn write_dunder_methods(module: &str, class: &str, present: &BTreeSet<&str>) -> String {
    let mut out = String::new();
    for info in DUNDER_METHODS { if !present.contains(info.name)
            || is_dunder_excluded(module, class, info.name) { continue; }
        let over = class_override(module, class, info.name);
        let return_type = over.return_type.as_deref().unwrap_or(info.return_type);
        if over.overloads.is_empty() {
            out.push_str(&format!("   .. method:: {}{}\n\n", info.name, info.signature));
            for param in info.params { let type_str = over.params.iter()
                    .find(|(n, _)| n == param.name).map(|(_, t)| t.as_str())
                    .unwrap_or(param.type_str);
                out.push_str(&format!("      :param {}: {}\n      :type {}: {}\n",
                    param.name, param.description, param.name, type_str)); }
            if !return_type.is_empty() {
                out.push_str(&format!("      :rtype: {}\n", return_type)); }
            out.push('\n'); }
        else { for (operand, ret) in &over.overloads {
            out.push_str(&format!("   .. method:: {}(other)\n      :noindex:\n\n", info.name));
            out.push_str(&format!("      :type other: {}\n      :rtype: {}\n\n", operand, ret)); } } }
    out }
pub fn format_operator_as_module(op_id: &str) -> String {
    format!("bpy.ops.{}", op_id) }
pub fn format_description_and_type_info(description: &str, type_info: &str) -> String {
    if type_info.is_empty() { description.to_string() }
    else if description.is_empty() { type_info.to_string() }
    else { format!("{} {}", description, type_info) } }
/// bpy.context member type string: list members become list[Type].
pub fn context_member_type(member: &str) -> Option<String> {
    CONTEXT_TYPE_MAP.iter().find(|(name, _)| *name == member).map(|(_, types)| {
        types.iter().map(|(t, is_list)| if *is_list { format!("list[:class:`{}`]", t) }
            else { format!(":class:`{}`", t) }).collect::<Vec<_>>().join(" | ") }) }
pub fn pyrna_enum2sphinx(items: &[(&str, &str, &str)], use_empty_descriptions: bool) -> String {
    let mut out = String::new();
    for (identifier, name, description) in items {
        if description.is_empty() && !use_empty_descriptions { continue; }
        out.push_str(&format!("   - ``{}``", identifier));
        if !name.is_empty() { out.push_str(&format!(" -- {}", name)); }
        if !description.is_empty() { out.push_str(&format!(", {}", description)); }
        out.push('\n'); } out }
#[derive(Clone, Debug, Default)] pub struct RnaProp { pub identifier: String, pub name: String,
    pub description: String, pub type_description: String, pub enum_items: Vec<(String, String, String)>,
    pub is_readonly: bool, pub deprecated: Option<(String, (u32, u32, u32), (u32, u32, u32))> }
pub fn pyrna_deprecated_directive(ident: &str,
        deprecated: &Option<(String, (u32, u32, u32), (u32, u32, u32))>) -> String {
    match deprecated { None => String::new(), Some((note, current, removal)) => format!(
        "{}.. deprecated:: {}.{}\n\n{}   {} (removal in {}.{})\n\n", ident, current.0, current.1,
        ident, note, removal.0, removal.1) } }
pub fn pyrna_prop_body2sphinx(ident: &str, prop: &RnaProp) -> String { let mut out = String::new();
    if !prop.description.is_empty() {
        out.push_str(&write_indented_lines(ident, Some(&prop.description), false)); out.push('\n'); }
    if !prop.enum_items.is_empty() { let items: Vec<(&str, &str, &str)> = prop.enum_items.iter()
            .map(|(a, b, c)| (a.as_str(), b.as_str(), c.as_str())).collect();
        out.push_str(&pyrna_enum2sphinx(&items, true)); out.push('\n'); }
    out.push_str(&format!("{}:type: {}\n", ident, prop.type_description));
    if prop.is_readonly { out.push_str(&format!("\n{}(readonly)\n", ident)); }
    out.push_str(&pyrna_deprecated_directive(ident, &prop.deprecated)); out }
#[derive(Clone, Debug, Default)] pub struct RnaStruct { pub identifier: String,
    pub module_name: String, pub base: Option<String>, pub description: String,
    pub properties: Vec<RnaProp>, pub functions: Vec<(String, String, Vec<RnaProp>, Vec<RnaProp>)>,
    pub references: Vec<String> }
pub fn is_struct_documented(identifier: &str, filter_types: &Option<Vec<String>>) -> bool {
    match filter_types { None => true,
        Some(filter) => filter.is_empty() || filter.iter().any(|f| f == identifier) } }
/// write_struct: class directive, base, description, properties, functions.
pub fn write_struct(struct_info: &RnaStruct) -> String { let mut out = String::new();
    out.push_str(&title_string(&struct_info.identifier, '=', false));
    out.push_str(&format!(".. class:: {}\n\n", struct_info.identifier));
    if let Some(base) = &struct_info.base {
        out.push_str(&format!("   Base class: :class:`{}`\n\n", base)); }
    if !struct_info.description.is_empty() {
        out.push_str(&write_indented_lines("   ", Some(&struct_info.description), false));
        out.push('\n'); }
    for prop in &struct_info.properties {
        if RNA_EXCLUDE.iter().any(|(s, props)| *s == struct_info.identifier
            && props.contains(&prop.identifier.as_str())) { continue; }
        out.push_str(&format!("   .. attribute:: {}\n\n", prop.identifier));
        out.push_str(&pyrna_prop_body2sphinx("      ", prop)); out.push('\n'); }
    for (name, description, args, returns) in &struct_info.functions {
        let arg_str = args.iter().map(|a| a.identifier.clone()).collect::<Vec<_>>().join(", ");
        out.push_str(&format!("   .. method:: {}({})\n\n", name, arg_str));
        if !description.is_empty() {
            out.push_str(&write_indented_lines("      ", Some(description), false)); out.push('\n'); }
        for arg in args { out.push_str(&format!("      :param {}: {}\n      :type {}: {}\n",
            arg.identifier, arg.description, arg.identifier, arg.type_description)); }
        for ret in returns { out.push_str(&format!("      :return: {}\n      :rtype: {}\n",
            ret.description, ret.type_description)); }
        out.push('\n'); }
    if !struct_info.references.is_empty() { out.push_str("   .. seealso::\n\n");
        for reference in &struct_info.references {
            out.push_str(&format!("      :class:`{}`\n", reference)); } out.push('\n'); }
    out }
pub fn write_ops(operators: &[(&str, &str, &[RnaProp])]) -> String { let mut out = String::new();
    for (module_name, func_name, args) in operators {
        out.push_str(&format!(".. function:: {}.{}({})\n\n", module_name, func_name,
            args.iter().map(|a| a.identifier.clone()).collect::<Vec<_>>().join(", ")));
        for arg in *args { out.push_str(&format!("   :param {}: {}\n   :type {}: {}\n",
            arg.identifier, arg.description, arg.identifier, arg.type_description)); }
        out.push('\n'); } out }
pub fn write_rst_index(exclude_info_docs: bool) -> String { let mut out =
    title_string("Blender Python API", '=', true);
    if !exclude_info_docs { for (file, description) in INFO_DOCS {
        out.push_str(&format!("- :doc:`{}` -- {}\n", file.trim_end_matches(".rst"), description)); }
        out.push('\n'); } out }
pub fn write_rst_types_index(type_names: &[&str]) -> String {
    let mut out = title_string("bpy.types", '=', false);
    out.push_str(".. module:: bpy.types\n\n.. toctree::\n   :maxdepth: 1\n\n");
    for name in type_names { out.push_str(&format!("   bpy.types.{}\n", name)); } out }
pub fn write_rst_ops_index(op_modules: &[&str]) -> String {
    let mut out = title_string("bpy.ops", '=', false);
    out.push_str(".. module:: bpy.ops\n\n.. toctree::\n   :maxdepth: 1\n\n");
    for name in op_modules { out.push_str(&format!("   bpy.ops.{}\n", name)); } out }
/// C-API bpy.types classes: not RNA-derived, not private, not core types.
pub fn bpy_types_capi_iter(names: &[(&str, bool)]) -> Vec<&str> { names.iter()
    .filter(|(name, is_rna)| !is_rna && !name.starts_with('_')
        && !BPY_TYPES_CORE_CAPI.contains(name)).map(|(name, _)| *name).collect() }
pub fn write_rst_enum_items(key: &str, items: &[(&str, &str, &str)]) -> String {
    let mut out = title_string(key, '=', false);
    out.push_str(&pyrna_enum2sphinx(items, true)); out }
pub fn enum_shared_link(enum_pointer_id: Option<&str>) -> Option<String> {
    enum_pointer_id.map(|id| format!(":ref:`rna_enum_{}`", id)) }
/// copy_handwritten_extra destination: `..` parts become `__`.
pub fn extra_source_dest(basepath: &Path, rel: &str) -> PathBuf { let mut dest = basepath.to_path_buf();
    for part in rel.split('/') { dest.push(if part == ".." { "__" } else { part }); } dest }
pub fn format_config(template: &str, version_string: &str, version_dots: &str,
        revision_timestamp: i64, revision: &str) -> String {
    let declare = |s: &str| format!("\" {:?} \"", s);
    template.replace("${BLENDER_VERSION_STRING}", &declare(version_string))
        .replace("${BLENDER_VERSION_DOTS}", &declare(version_dots))
        .replace("${BLENDER_REVISION_TIMESTAMP}", &declare(&revision_timestamp.to_string()))
        .replace("${BLENDER_REVISION}", &declare(revision)) }
/// align_sphinx_in_to_sphinx_in_tmp plan: (remove, copy) file names.
pub fn align_plan(src_files: &BTreeSet<String>, dst_files: &BTreeSet<String>,
        identical: &BTreeSet<String>) -> (Vec<String>, Vec<String>) {
    (dst_files.difference(src_files).cloned().collect(),
     src_files.iter().filter(|f| !identical.contains(*f)).cloned().collect()) }
/// refactor_sphinx_log: keep warning/error lines, sorted, aligned columns.
pub fn refactor_sphinx_log(log: &str, sphinx_in: &Path) -> String {
    let mut entries: BTreeSet<(String, String, String)> = BTreeSet::new();
    for line in log.lines() { let lower = line.to_lowercase();
        if lower.contains("warning") || lower.contains("error") {
            let parts: Vec<&str> = line.trim().splitn(3, char::is_whitespace)
                .filter(|p| !p.is_empty()).collect();
            if parts.len() == 3 { let location = Path::new(parts[0])
                    .strip_prefix(sphinx_in).map(|p| p.to_string_lossy().into_owned())
                    .unwrap_or_else(|_| parts[0].to_string());
                entries.insert((parts[1].to_string(), location, parts[2].to_string())); } } }
    entries.iter().map(|(kind, location, msg)| format!("{:<12} {}\n             {}\n",
        kind, location, msg)).collect() }
/// setup_blender/teardown_blender: snapshot and clear handler lists, restore after.
pub fn setup_handlers(lists: &mut Vec<Vec<String>>) -> Vec<Vec<String>> {
    let snapshot = lists.clone(); for list in lists.iter_mut() { list.clear(); } snapshot }
pub fn teardown_handlers(lists: &mut Vec<Vec<String>>, snapshot: Vec<Vec<String>>) {
    *lists = snapshot; }
/// rna2sphinx step order, honouring exclusions and feature flags.
pub fn rna2sphinx_steps(global: &Global) -> Vec<&'static str> { let mut steps =
    vec!["write_rst_index"];
    if !global.exclude_modules.contains("bpy.context") { steps.push("pycontext2sphinx"); }
    steps.extend(["write_rst_bpy", "write_rst_types_index", "write_rst_ops_index",
        "write_rst_msgbus", "write_rst_bpy_types_capi", "pyrna2sphinx", "write_rst_data",
        "write_rst_importable_modules"]);
    if USE_SHARED_RNA_ENUM_ITEMS_STATIC { steps.push("write_rst_enum_items_and_index"); }
    if USE_RNA_TYPES_WITH_CUSTOM_PROPERTY_INDEX {
        steps.push("write_rst_rna_types_with_custom_property_support"); }
    steps.extend(["copy_handwritten_rsts", "copy_handwritten_extra"]); steps }
/// main() orchestration plan; exit code is 1 when State.error_count > 0.
pub fn main_plan(global: &Global) -> Vec<&'static str> { let mut steps = vec![
    "global_create", "State.reset", "setup_monkey_patch", "setup_blender",
    "mkdir output_dir/sphinx_in", "copy_sphinx_files", "format_config", "rna2sphinx"];
    if global.args.changelog { steps.push("generate_changelog"); }
    if global.args.full_rebuild { steps.push("replace sphinx_in with sphinx_in_tmp"); }
    else { steps.push("align_sphinx_in_to_sphinx_in_tmp"); }
    steps.push("report unused examples");
    if global.args.sphinx_build { steps.push("sphinx-build (html)"); }
    if global.args.sphinx_build_pdf { steps.push("sphinx-build (latex) + make"); }
    if global.args.pack_reference { steps.push("pack_reference"); }
    steps.push("teardown_blender"); steps }
pub fn exit_code(state: &State) -> i64 { if state.error_count > 0 { 1 } else { 0 } }
#[cfg(test)] mod tests { use super::*;
    #[test] fn args_and_global() { let args = handle_args(&["--partial=bmesh.*", "-B"]).unwrap();
        assert_eq!(args.partial, "bmesh.*"); assert!(args.sphinx_build);
        let global = global_create(args, Path::new("/doc"), (4, 4), true, true);
        assert!(!global.exclude_modules.contains("bmesh.types"));
        assert!(global.exclude_modules.contains("gpu"));
        assert_eq!(global.output_base_name, "blender_python_reference_4_4"); }
    #[test] fn rst_helpers() { assert_eq!(escape_rst("a`b|c*d\\e"), "a\\`b\\|c\\*d\\\\e");
        assert_eq!(title_string("Hi", '=', false), "Hi\n==\n\n");
        assert!(is_attr_private("bpy.types", "_hidden"));
        assert!(!is_attr_private("bpy.props", "_PropertyDeferred"));
        let (text, line_no, has) = example_extract_docstring("\"\"\"\nTitle\n\"\"\"\ncode\n");
        assert_eq!(text, "Title"); assert!(has); assert!(line_no >= 4); }
    #[test] fn dunders_and_context() { assert!(DUNDER_METHODS.iter().any(|d| d.name == "__add__"));
        assert!(is_dunder_excluded("mathutils", "Matrix", "__lt__"));
        assert_eq!(context_member_type("active_object").as_deref(), Some(":class:`Object`"));
        assert_eq!(context_member_type("editable_objects").as_deref(),
            Some("list[:class:`Object`]")); } }

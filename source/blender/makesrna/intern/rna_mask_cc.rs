//! RNA definition of `Mask` and its layer/spline/point sub-structs.
//!
//! Ports all struct, property and collection-function metadata (enum
//! tables with DNA-verified values, ranges, SDNA fields and flag bits,
//! update callbacks) plus the accessor logic over a local mask model:
//! active layer/spline/point handling, handle coordinates and types
//! (including the aligned-stick fixup), frame-range clamping, layer
//! rename with uniqueness, and the layers/splines/points collection
//! add/remove/clear functions with their error reports. Movie-clip
//! tracking parent evaluation, exact BKE auto-handle calculation,
//! layer-shape animation bookkeeping and DEG/WM notifications are
//! modelled or recorded rather than performed live.

pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_mask.cc";
pub const ORIGINAL_LINES: u32 = 1209;
pub const STATUS: &str = "written-partial: all Mask/MaskLayer/MaskSpline/MaskSplinePoint/MaskSplinePointUW/MaskParent/MaskLayers/MaskSplines/MaskSplinePoints metadata, enum tables and accessors ported over a local model; omitted live-kernel effects: movie-clip tracking parent evaluation (BKE_tracking/BKE_movieclip coordinate remap), exact BKE_mask_calc_handle_point/_auto handle solving (aligned-stick fixup ported, auto handles approximated from neighbours), BKE_mask_layer_rename animation-path fixing beyond name uniqueness, layer-shape (splines_shapes) animation data updates on point add/remove beyond recorded counts, DEG tagging and WM notifiers beyond counters, animdata common properties (rna_def_animdata_common)";

// DNA-verified constants -------------------------------------------------
pub const MAX_ID_NAME: usize = 258; // DNA_ID.h
pub const SELECT: i32 = 1; // DNA_object_types.h
pub const MINFRAME: i32 = 0; // DNA_scene_types.h
pub const MAXFRAME: i32 = 1048574;
/// `ID_MC = MAKE_ID2('M','C')`, `MAKE_ID2(c,d) = (d << 8) | c`.
pub const ID_MC: i32 = (b'C' as i32) << 8 | (b'M' as i32);

pub const MASK_PARENT_POINT_TRACK: i32 = 0;
pub const MASK_PARENT_PLANE_TRACK: i32 = 1;
pub const MASK_SPLINE_CYCLIC: i32 = 1 << 1;
pub const MASK_SPLINE_NOFILL: i32 = 1 << 2;
pub const MASK_SPLINE_NOINTERSECT: i32 = 1 << 3;
pub const MASK_SPLINE_INTERP_LINEAR: i32 = 1;
pub const MASK_SPLINE_INTERP_EASE: i32 = 2;
pub const MASK_SPLINE_OFFSET_EVEN: i32 = 0;
pub const MASK_SPLINE_OFFSET_SMOOTH: i32 = 1;
pub const MASK_HIDE_VIEW: i32 = 1 << 0;
pub const MASK_HIDE_SELECT: i32 = 1 << 1;
pub const MASK_HIDE_RENDER: i32 = 1 << 2;
pub const MASK_BLEND_ADD: i32 = 0;
pub const MASK_BLEND_SUBTRACT: i32 = 1;
pub const MASK_BLEND_LIGHTEN: i32 = 2;
pub const MASK_BLEND_DARKEN: i32 = 3;
pub const MASK_BLEND_MUL: i32 = 4;
pub const MASK_BLEND_REPLACE: i32 = 5;
pub const MASK_BLEND_DIFFERENCE: i32 = 6;
pub const MASK_BLEND_MERGE_ADD: i32 = 7;
pub const MASK_BLEND_MERGE_SUBTRACT: i32 = 8;
pub const MASK_BLENDFLAG_INVERT: i32 = 1 << 0;
pub const MASK_LAYERFLAG_SELECT: i32 = 1 << 5;
pub const MASK_LAYERFLAG_FILL_DISCRETE: i32 = 1 << 6;
pub const MASK_LAYERFLAG_FILL_OVERLAP: i32 = 1 << 7;
pub const MASK_FILL_SOLVER_SWEEP_LINE: i32 = 0;
pub const MASK_FILL_SOLVER_CDT: i32 = 1;
// eBezTriple_Handle (DNA_curve_enums.h)
pub const HD_FREE: i32 = 0;
pub const HD_AUTO: i32 = 1;
pub const HD_VECT: i32 = 2;
pub const HD_ALIGN: i32 = 3;
pub const HD_ALIGN_DOUBLESIDE: i32 = 5;
// eTool_ProportionalFalloff (DNA_scene_types.h), curve-only subset
pub const PROP_SMOOTH: i32 = 0;
pub const PROP_SPHERE: i32 = 1;
pub const PROP_ROOT: i32 = 2;
pub const PROP_SHARP: i32 = 3;
pub const PROP_LIN: i32 = 4;
pub const PROP_INVSQUARE: i32 = 7;

// Metadata types ---------------------------------------------------------
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PropKind {
    Bool,
    Int,
    Float,
    FloatArray,
    String,
    Enum,
    Pointer,
    Collection,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EnumItem {
    pub value: i32,
    pub identifier: &'static str,
    pub icon: &'static str,
    pub name: &'static str,
    pub description: &'static str,
}

const fn ei(value: i32, identifier: &'static str, name: &'static str, desc: &'static str) -> EnumItem {
    EnumItem { value, identifier, icon: "", name, description: desc }
}

pub const MASK_ID_TYPE_ITEMS: &[EnumItem] = &[
    EnumItem { value: ID_MC, identifier: "MOVIECLIP", icon: "ICON_SEQUENCE",
               name: "Movie Clip", description: "" },
];
pub const MASK_PARENT_TYPE_ITEMS: &[EnumItem] = &[
    ei(MASK_PARENT_POINT_TRACK, "POINT_TRACK", "Point Track", ""),
    ei(MASK_PARENT_PLANE_TRACK, "PLANE_TRACK", "Plane Track", ""),
];
pub const HANDLE_TYPE_ITEMS: &[EnumItem] = &[
    ei(HD_AUTO, "AUTO", "Auto", ""),
    ei(HD_VECT, "VECTOR", "Vector", ""),
    ei(HD_ALIGN, "ALIGNED", "Aligned Single", ""),
    ei(HD_ALIGN_DOUBLESIDE, "ALIGNED_DOUBLESIDE", "Aligned", ""),
    ei(HD_FREE, "FREE", "Free", ""),
];
pub const SPLINE_INTERPOLATION_ITEMS: &[EnumItem] = &[
    ei(MASK_SPLINE_INTERP_LINEAR, "LINEAR", "Linear", ""),
    ei(MASK_SPLINE_INTERP_EASE, "EASE", "Ease", ""),
];
pub const SPLINE_OFFSET_MODE_ITEMS: &[EnumItem] = &[
    ei(MASK_SPLINE_OFFSET_EVEN, "EVEN", "Even", "Calculate even feather offset"),
    ei(MASK_SPLINE_OFFSET_SMOOTH, "SMOOTH", "Smooth",
       "Calculate feather offset as a second curve"),
];
pub const MASK_LAYER_BLEND_ITEMS: &[EnumItem] = &[
    ei(MASK_BLEND_MERGE_ADD, "MERGE_ADD", "Merge Add", ""),
    ei(MASK_BLEND_MERGE_SUBTRACT, "MERGE_SUBTRACT", "Merge Subtract", ""),
    ei(MASK_BLEND_ADD, "ADD", "Add", ""),
    ei(MASK_BLEND_SUBTRACT, "SUBTRACT", "Subtract", ""),
    ei(MASK_BLEND_LIGHTEN, "LIGHTEN", "Lighten", ""),
    ei(MASK_BLEND_DARKEN, "DARKEN", "Darken", ""),
    ei(MASK_BLEND_MUL, "MUL", "Multiply", ""),
    ei(MASK_BLEND_REPLACE, "REPLACE", "Replace", ""),
    ei(MASK_BLEND_DIFFERENCE, "DIFFERENCE", "Difference", ""),
];
pub const FILL_SOLVER_ITEMS: &[EnumItem] = &[
    ei(MASK_FILL_SOLVER_SWEEP_LINE, "SWEEP_LINE", "Sweep Line",
       "Fast without support for self-intersection"),
    ei(MASK_FILL_SOLVER_CDT, "CDT", "Delaunay",
       "Constrained Delaunay Triangulation (CDT), robust with support for self-intersections"),
];
pub const FALLOFF_CURVE_ONLY_ITEMS: &[EnumItem] = &[
    EnumItem { value: PROP_SMOOTH, identifier: "SMOOTH", icon: "ICON_SMOOTHCURVE",
               name: "Smooth", description: "Smooth falloff" },
    EnumItem { value: PROP_SPHERE, identifier: "SPHERE", icon: "ICON_SPHERECURVE",
               name: "Sphere", description: "Spherical falloff" },
    EnumItem { value: PROP_ROOT, identifier: "ROOT", icon: "ICON_ROOTCURVE",
               name: "Root", description: "Root falloff" },
    EnumItem { value: PROP_INVSQUARE, identifier: "INVERSE_SQUARE",
               icon: "ICON_INVERSESQUARECURVE", name: "Inverse Square",
               description: "Inverse Square falloff" },
    EnumItem { value: PROP_SHARP, identifier: "SHARP", icon: "ICON_SHARPCURVE",
               name: "Sharp", description: "Sharp falloff" },
    EnumItem { value: PROP_LIN, identifier: "LINEAR", icon: "ICON_LINCURVE",
               name: "Linear", description: "Linear falloff" },
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PropDef {
    pub struct_name: &'static str,
    pub identifier: &'static str,
    pub kind: PropKind,
    pub subtype: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    pub sdna: &'static str,
    pub flag_bit: i32,
    pub sdna_negative: bool,
    pub array_len: usize,
    pub range: (f64, f64),
    pub soft_range: (f64, f64),
    pub step: f64,
    pub default_int: i64,
    pub maxlength: usize,
    pub struct_type: &'static str,
    pub collection_srna: &'static str,
    pub enum_items: &'static [EnumItem],
    pub getter: &'static str,
    pub setter: &'static str,
    pub update: &'static str,
    pub editable: bool,
    pub never_null: bool,
    pub never_unlink: bool,
    pub animatable: bool,
    pub name_property: bool,
    pub id_refcount: bool,
}

const fn prop(struct_name: &'static str, identifier: &'static str, kind: PropKind) -> PropDef {
    PropDef {
        struct_name, identifier, kind,
        subtype: "", label: "", description: "", sdna: "",
        flag_bit: 0, sdna_negative: false, array_len: 0,
        range: (f64::NEG_INFINITY, f64::INFINITY),
        soft_range: (f64::NEG_INFINITY, f64::INFINITY),
        step: 0.0, default_int: 0, maxlength: 0,
        struct_type: "", collection_srna: "", enum_items: &[],
        getter: "", setter: "", update: "",
        editable: true, never_null: false, never_unlink: false,
        animatable: true, name_property: false, id_refcount: true,
    }
}

impl PropDef {
    const fn subtype(mut self, v: &'static str) -> Self { self.subtype = v; self }
    const fn label(mut self, v: &'static str) -> Self { self.label = v; self }
    const fn desc(mut self, v: &'static str) -> Self { self.description = v; self }
    const fn sdna(mut self, v: &'static str) -> Self { self.sdna = v; self }
    const fn flag(mut self, field: &'static str, bit: i32) -> Self {
        self.sdna = field; self.flag_bit = bit; self
    }
    const fn flag_negative(mut self, field: &'static str, bit: i32) -> Self {
        self.sdna = field; self.flag_bit = bit; self.sdna_negative = true; self
    }
    const fn array_len(mut self, v: usize) -> Self { self.array_len = v; self }
    const fn range(mut self, lo: f64, hi: f64) -> Self { self.range = (lo, hi); self }
    const fn soft_range(mut self, lo: f64, hi: f64) -> Self { self.soft_range = (lo, hi); self }
    const fn step(mut self, v: f64) -> Self { self.step = v; self }
    const fn default_int(mut self, v: i64) -> Self { self.default_int = v; self }
    const fn maxlength(mut self, v: usize) -> Self { self.maxlength = v; self }
    const fn struct_type(mut self, v: &'static str) -> Self { self.struct_type = v; self }
    const fn collection_srna(mut self, v: &'static str) -> Self { self.collection_srna = v; self }
    const fn items(mut self, v: &'static [EnumItem]) -> Self { self.enum_items = v; self }
    const fn getter(mut self, v: &'static str) -> Self { self.getter = v; self }
    const fn setter(mut self, v: &'static str) -> Self { self.setter = v; self }
    const fn update(mut self, v: &'static str) -> Self { self.update = v; self }
    const fn never_null(mut self) -> Self { self.never_null = true; self }
    const fn never_unlink(mut self) -> Self { self.never_unlink = true; self }
    const fn not_animatable(mut self) -> Self { self.animatable = false; self }
    const fn name_property(mut self) -> Self { self.name_property = true; self }
    const fn no_id_refcount(mut self) -> Self { self.id_refcount = false; self }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StructDef {
    pub identifier: &'static str,
    pub parent: &'static str,
    pub sdna: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    pub path_func: &'static str,
    pub icon: &'static str,
}

const fn sdef(identifier: &'static str, label: &'static str, desc: &'static str) -> StructDef {
    StructDef { identifier, parent: "", sdna: "", label, description: desc,
                path_func: "", icon: "" }
}

pub const STRUCTS: &[StructDef] = &[
    sdef("MaskParent", "Mask Parent", "Parenting settings for masking element"),
    sdef("MaskSplinePointUW", "Mask Spline UW Point",
         "Single point in spline segment defining feather"),
    sdef("MaskSplinePoint", "Mask Spline Point",
         "Single point in spline used for defining mask"),
    StructDef { sdna: "MaskLayer", ..sdef("MaskSplines", "Mask Splines",
                                           "Collection of masking splines") },
    StructDef { sdna: "MaskSpline", ..sdef("MaskSplinePoints", "Mask Spline Points",
                                            "Collection of masking spline points") },
    sdef("MaskSpline", "Mask spline", "Single spline used for defining mask shape"),
    StructDef { path_func: "rna_MaskLayer_path",
                ..sdef("MaskLayer", "Mask Layer", "Single layer used for masking pixels") },
    StructDef { sdna: "Mask", ..sdef("MaskLayers", "Mask Layers",
                                      "Collection of layers used by mask") },
    StructDef { parent: "ID", icon: "ICON_MOD_MASK",
                ..sdef("Mask", "Mask", "Mask data-block defining mask for compositing") },
];

const UPD_DATA: &str = "rna_Mask_update_data";
const UPD_PARENT: &str = "rna_Mask_update_parent";

pub const PROPERTIES: &[PropDef] = &[
    // MaskParent
    prop("MaskParent", "id", PropKind::Pointer).struct_type("ID").no_id_refcount()
        .label("ID")
        .desc("ID-block to which masking element would be parented to or to its property")
        .getter("rna_MaskParent_id_typef").update(UPD_PARENT),
    prop("MaskParent", "id_type", PropKind::Enum).sdna("id_type")
        .items(MASK_ID_TYPE_ITEMS).default_int(ID_MC as i64)
        .setter("rna_MaskParent_id_type_set").label("ID Type")
        .desc("Type of ID-block that can be used").update(UPD_PARENT),
    prop("MaskParent", "type", PropKind::Enum).items(MASK_PARENT_TYPE_ITEMS)
        .label("Parent Type").desc("Parent Type").update(UPD_PARENT),
    prop("MaskParent", "parent", PropKind::String).label("Parent")
        .desc("Name of parent object in specified data-block to which parenting happens")
        .maxlength(MAX_ID_NAME - 2).update(UPD_PARENT),
    prop("MaskParent", "sub_parent", PropKind::String).label("Sub Parent")
        .desc("Name of parent sub-object in specified data-block to which parenting happens")
        .maxlength(MAX_ID_NAME - 2).update(UPD_PARENT),
    // MaskSplinePointUW
    prop("MaskSplinePointUW", "u", PropKind::Float).sdna("u").range(0.0, 1.0)
        .label("U").desc("U coordinate of point along spline segment").update(UPD_DATA),
    prop("MaskSplinePointUW", "weight", PropKind::Float).sdna("w").range(0.0, 1.0)
        .label("Weight").desc("Weight of feather point").update(UPD_DATA),
    prop("MaskSplinePointUW", "select", PropKind::Bool).flag("flag", SELECT)
        .label("Select").desc("Selection status").update(UPD_DATA),
    // MaskSplinePoint
    prop("MaskSplinePoint", "handle_left", PropKind::FloatArray).array_len(2)
        .subtype("PROP_TRANSLATION")
        .getter("rna_MaskSplinePoint_handle1_get").setter("rna_MaskSplinePoint_handle1_set")
        .label("Handle 1").desc("Coordinates of the first handle").update(UPD_DATA),
    prop("MaskSplinePoint", "co", PropKind::FloatArray).array_len(2)
        .subtype("PROP_TRANSLATION")
        .getter("rna_MaskSplinePoint_ctrlpoint_get").setter("rna_MaskSplinePoint_ctrlpoint_set")
        .label("Control Point").desc("Coordinates of the control point").update(UPD_DATA),
    prop("MaskSplinePoint", "handle_right", PropKind::FloatArray).array_len(2)
        .subtype("PROP_TRANSLATION")
        .getter("rna_MaskSplinePoint_handle2_get").setter("rna_MaskSplinePoint_handle2_set")
        .label("Handle 2").desc("Coordinates of the second handle").update(UPD_DATA),
    prop("MaskSplinePoint", "handle_type", PropKind::Enum).items(HANDLE_TYPE_ITEMS)
        .getter("rna_MaskSplinePoint_handle_type_get")
        .setter("rna_MaskSplinePoint_handle_type_set")
        .label("Handle Type").desc("Handle type").update(UPD_DATA),
    prop("MaskSplinePoint", "handle_left_type", PropKind::Enum).items(HANDLE_TYPE_ITEMS)
        .getter("rna_MaskSplinePoint_handle_left_type_get")
        .setter("rna_MaskSplinePoint_handle_left_type_set")
        .label("Handle 1 Type").desc("Handle type").update(UPD_DATA),
    prop("MaskSplinePoint", "handle_right_type", PropKind::Enum).items(HANDLE_TYPE_ITEMS)
        .getter("rna_MaskSplinePoint_handle_right_type_get")
        .setter("rna_MaskSplinePoint_handle_right_type_set")
        .label("Handle 2 Type").desc("Handle type").update(UPD_DATA),
    prop("MaskSplinePoint", "weight", PropKind::Float).sdna("bezt.weight").range(0.0, 1.0)
        .label("Weight").desc("Weight of the point").update(UPD_DATA),
    prop("MaskSplinePoint", "select", PropKind::Bool).flag("bezt.f2", SELECT)
        .label("Select")
        .desc("Selection status of the control point. (Deprecated: use Select Control Point instead)")
        .update(UPD_DATA),
    prop("MaskSplinePoint", "select_left_handle", PropKind::Bool).flag("bezt.f1", SELECT)
        .label("Select Left Handle").desc("Selection status of the left handle").update(UPD_DATA),
    prop("MaskSplinePoint", "select_control_point", PropKind::Bool).flag("bezt.f2", SELECT)
        .label("Select Control Point").desc("Selection status of the control point").update(UPD_DATA),
    prop("MaskSplinePoint", "select_right_handle", PropKind::Bool).flag("bezt.f3", SELECT)
        .label("Select Right Handle").desc("Selection status of the right handle").update(UPD_DATA),
    prop("MaskSplinePoint", "select_single_handle", PropKind::Bool)
        .getter("rna_MaskSplinePoint_handle_single_select_get")
        .setter("rna_MaskSplinePoint_handle_single_select_set")
        .label("Select Aligned Single Handle")
        .desc("Selection status of the Aligned Single handle").update(UPD_DATA),
    prop("MaskSplinePoint", "parent", PropKind::Pointer).never_null().struct_type("MaskParent"),
    prop("MaskSplinePoint", "feather_points", PropKind::Collection)
        .struct_type("MaskSplinePointUW").sdna("uw")
        .label("Feather Points").desc("Points defining feather"),
    // MaskSplines (collection struct on MaskLayer)
    prop("MaskSplines", "active", PropKind::Pointer).struct_type("MaskSpline")
        .getter("rna_MaskLayer_active_spline_get").setter("rna_MaskLayer_active_spline_set")
        .never_unlink().label("Active Spline").desc("Active spline of masking layer"),
    prop("MaskSplines", "active_point", PropKind::Pointer).struct_type("MaskSplinePoint")
        .getter("rna_MaskLayer_active_spline_point_get")
        .setter("rna_MaskLayer_active_spline_point_set")
        .never_unlink().label("Active Point").desc("Active point of masking layer"),
    // MaskSpline
    prop("MaskSpline", "offset_mode", PropKind::Enum).sdna("offset_mode")
        .items(SPLINE_OFFSET_MODE_ITEMS).label("Feather Offset")
        .desc("The method used for calculating the feather offset").update(UPD_DATA),
    prop("MaskSpline", "weight_interpolation", PropKind::Enum).sdna("weight_interp")
        .items(SPLINE_INTERPOLATION_ITEMS).label("Weight Interpolation")
        .desc("The type of weight interpolation for spline").update(UPD_DATA),
    prop("MaskSpline", "use_cyclic", PropKind::Bool).not_animatable()
        .flag("flag", MASK_SPLINE_CYCLIC).label("Cyclic")
        .desc("Make this spline a closed loop").update(UPD_DATA),
    prop("MaskSpline", "use_fill", PropKind::Bool).not_animatable()
        .flag_negative("flag", MASK_SPLINE_NOFILL).label("Fill")
        .desc("Make this spline filled").update(UPD_DATA),
    prop("MaskSpline", "use_self_intersection_check", PropKind::Bool).not_animatable()
        .flag("flag", MASK_SPLINE_NOINTERSECT).label("Self Intersection Check")
        .desc("Prevent feather from self-intersections").update(UPD_DATA),
    prop("MaskSpline", "points", PropKind::Collection).struct_type("MaskSplinePoint")
        .sdna("points").label("Points").desc("Collection of points")
        .collection_srna("MaskSplinePoints"),
    // MaskLayer
    prop("MaskLayer", "name", PropKind::String).label("Name")
        .desc("Unique name of layer").setter("rna_MaskLayer_name_set")
        .maxlength(MAX_ID_NAME - 2).update(UPD_DATA).name_property(),
    prop("MaskLayer", "splines", PropKind::Collection).struct_type("MaskSpline")
        .getter("rna_MaskLayer_splines_begin").label("Splines")
        .desc("Collection of splines which defines this layer").collection_srna("MaskSplines"),
    prop("MaskLayer", "hide", PropKind::Bool).flag("visibility_flag", MASK_HIDE_VIEW)
        .label("Restrict View").desc("Restrict visibility in the viewport")
        .update("NC_MASK|ND_DRAW"),
    prop("MaskLayer", "hide_select", PropKind::Bool).flag("visibility_flag", MASK_HIDE_SELECT)
        .label("Restrict Select").desc("Restrict selection in the viewport")
        .update("NC_MASK|ND_DRAW"),
    prop("MaskLayer", "hide_render", PropKind::Bool).flag("visibility_flag", MASK_HIDE_RENDER)
        .label("Restrict Render").desc("Restrict renderability").update("NC_MASK|NA_EDITED"),
    prop("MaskLayer", "select", PropKind::Bool).flag("flag", MASK_LAYERFLAG_SELECT)
        .label("Select").desc("Layer is selected for editing in the Dope Sheet"),
    prop("MaskLayer", "alpha", PropKind::Float).sdna("alpha").soft_range(0.0, 1.0).step(0.1)
        .label("Opacity").desc("Render Opacity").update("NC_MASK|NA_EDITED"),
    prop("MaskLayer", "blend", PropKind::Enum).sdna("blend").items(MASK_LAYER_BLEND_ITEMS)
        .label("Blend").desc("Method of blending mask layers").update(UPD_DATA),
    prop("MaskLayer", "invert", PropKind::Bool).flag("blend_flag", MASK_BLENDFLAG_INVERT)
        .label("Invert").desc("Invert the mask black/white").update("NC_MASK|NA_EDITED"),
    prop("MaskLayer", "falloff", PropKind::Enum).sdna("falloff")
        .items(FALLOFF_CURVE_ONLY_ITEMS).label("Falloff")
        .desc("Falloff type of the feather").update("NC_MASK|NA_EDITED"),
    prop("MaskLayer", "fill_solver", PropKind::Enum).sdna("fill_solver")
        .items(FILL_SOLVER_ITEMS).label("Fill Solver")
        .desc("Triangulation solver for filling 2D curves").update("NC_MASK|ND_DRAW"),
    prop("MaskLayer", "use_fill_holes", PropKind::Bool)
        .flag_negative("flag", MASK_LAYERFLAG_FILL_DISCRETE)
        .label("Calculate Holes").desc("Calculate holes when filling overlapping curves")
        .update("NC_MASK|NA_EDITED"),
    prop("MaskLayer", "use_fill_overlap", PropKind::Bool)
        .flag("flag", MASK_LAYERFLAG_FILL_OVERLAP)
        .label("Calculate Overlap")
        .desc("Calculate self intersections and overlap before filling (only for the sweep-line solver)")
        .update("NC_MASK|NA_EDITED"),
    // MaskLayers (collection struct on Mask)
    prop("MaskLayers", "active", PropKind::Pointer).struct_type("MaskLayer")
        .getter("rna_Mask_layer_active_get").setter("rna_Mask_layer_active_set")
        .never_unlink().label("Active Shape").desc("Active layer in this mask"),
    // Mask
    prop("Mask", "layers", PropKind::Collection).struct_type("MaskLayer")
        .getter("rna_Mask_layers_begin").label("Layers")
        .desc("Collection of layers which defines this mask").collection_srna("MaskLayers"),
    prop("Mask", "active_layer_index", PropKind::Int).sdna("masklay_act").not_animatable()
        .getter("rna_Mask_layer_active_index_get").setter("rna_Mask_layer_active_index_set")
        .label("Active Shape Index")
        .desc("Index of active layer in list of all mask's layers").update("NC_MASK|ND_DRAW"),
    prop("Mask", "frame_start", PropKind::Int).subtype("PROP_TIME").not_animatable()
        .sdna("sfra").setter("rna_Mask_start_frame_set")
        .range(MINFRAME as f64, MAXFRAME as f64).label("Start Frame")
        .desc("First frame of the mask (used for sequencer)").update("NC_MASK|ND_DRAW"),
    prop("Mask", "frame_end", PropKind::Int).subtype("PROP_TIME").not_animatable()
        .sdna("efra").setter("rna_Mask_end_frame_set")
        .range(MINFRAME as f64, MAXFRAME as f64).label("End Frame")
        .desc("Final frame of the mask (used for sequencer)").update("NC_MASK|ND_DRAW"),
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FunctionDef {
    pub struct_name: &'static str,
    pub identifier: &'static str,
    pub impl_name: &'static str,
    pub description: &'static str,
    pub use_reports: bool,
    pub use_self_id: bool,
    pub params: &'static [PropDef],
}

const fn fdef(struct_name: &'static str, identifier: &'static str, impl_name: &'static str) -> FunctionDef {
    FunctionDef { struct_name, identifier, impl_name, description: "",
                  use_reports: false, use_self_id: false, params: &[] }
}

impl FunctionDef {
    const fn desc(mut self, v: &'static str) -> Self { self.description = v; self }
    const fn reports(mut self) -> Self { self.use_reports = true; self }
    const fn self_id(mut self) -> Self { self.use_self_id = true; self }
    const fn params(mut self, v: &'static [PropDef]) -> Self { self.params = v; self }
}

const PARAMS_SPLINE_NEW: &[PropDef] = &[
    prop("", "spline", PropKind::Pointer).struct_type("MaskSpline")
        .desc("The newly created spline").never_null(),
];
const PARAMS_SPLINE_REMOVE: &[PropDef] = &[
    prop("", "spline", PropKind::Pointer).struct_type("MaskSpline")
        .desc("The spline to remove").never_null(),
];
const PARAMS_POINTS_ADD: &[PropDef] = &[
    prop("", "count", PropKind::Int).label("Number")
        .desc("Number of points to add to the spline")
        .default_int(1).range(0.0, i32::MAX as f64),
];
const PARAMS_POINT_REMOVE: &[PropDef] = &[
    prop("", "point", PropKind::Pointer).struct_type("MaskSplinePoint")
        .desc("The point to remove").never_null(),
];
const PARAMS_LAYER_NEW: &[PropDef] = &[
    prop("", "name", PropKind::String).label("Name").desc("Name of new layer"),
    prop("", "layer", PropKind::Pointer).struct_type("MaskLayer")
        .desc("New mask layer").never_null(),
];
const PARAMS_LAYER_REMOVE: &[PropDef] = &[
    prop("", "layer", PropKind::Pointer).struct_type("MaskLayer")
        .desc("Shape to be removed").never_null(),
];

pub const FUNCTIONS: &[FunctionDef] = &[
    fdef("MaskSplines", "new", "rna_MaskLayer_spline_new").self_id()
        .desc("Add a new spline to the layer").params(PARAMS_SPLINE_NEW),
    fdef("MaskSplines", "remove", "rna_MaskLayer_spline_remove").self_id().reports()
        .desc("Remove a spline from a layer").params(PARAMS_SPLINE_REMOVE),
    fdef("MaskSplinePoints", "add", "rna_MaskSpline_points_add").self_id()
        .desc("Add a number of point to this spline").params(PARAMS_POINTS_ADD),
    fdef("MaskSplinePoints", "remove", "rna_MaskSpline_point_remove").self_id().reports()
        .desc("Remove a point from a spline").params(PARAMS_POINT_REMOVE),
    fdef("MaskLayers", "new", "rna_Mask_layers_new")
        .desc("Add layer to this mask").params(PARAMS_LAYER_NEW),
    fdef("MaskLayers", "remove", "rna_Mask_layers_remove").reports()
        .desc("Remove layer from this mask").params(PARAMS_LAYER_REMOVE),
    fdef("MaskLayers", "clear", "rna_Mask_layers_clear").desc("Remove all mask layers"),
];

pub fn property(struct_name: &str, identifier: &str) -> Option<&'static PropDef> {
    PROPERTIES.iter().find(|p| p.struct_name == struct_name && p.identifier == identifier)
}

// Local model ------------------------------------------------------------
#[derive(Clone, Debug)]
pub struct MaskParent {
    pub id_type: i32,
    pub parent_type: i32,
    /// (ID code, ID name) of the parented-to data-block.
    pub id: Option<(i32, String)>,
    pub parent: String,
    pub sub_parent: String,
    pub parent_orig: [f32; 2],
    pub parent_corners_orig: [[f32; 2]; 4],
}

impl Default for MaskParent {
    fn default() -> Self {
        Self {
            id_type: ID_MC,
            parent_type: MASK_PARENT_POINT_TRACK,
            id: None,
            parent: String::new(),
            sub_parent: String::new(),
            parent_orig: [0.0; 2],
            parent_corners_orig: [[0.0; 2]; 4],
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct MaskSplinePointUW {
    pub u: f32,
    pub w: f32,
    pub flag: i32,
}

#[derive(Clone, Debug)]
pub struct BezTriple {
    /// vec[0] = left handle, vec[1] = control point, vec[2] = right handle.
    pub vec: [[f32; 3]; 3],
    pub h1: i32,
    pub h2: i32,
    pub f1: i32,
    pub f2: i32,
    pub f3: i32,
    pub weight: f32,
}

impl Default for BezTriple {
    fn default() -> Self {
        Self { vec: [[0.0; 3]; 3], h1: HD_ALIGN, h2: HD_ALIGN,
               f1: 0, f2: 0, f3: 0, weight: 0.0 }
    }
}

#[derive(Clone, Debug, Default)]
pub struct MaskSplinePoint {
    pub bezt: BezTriple,
    pub uw: Vec<MaskSplinePointUW>,
    pub parent: MaskParent,
}

#[derive(Clone, Debug, Default)]
pub struct MaskSpline {
    pub flag: i32,
    pub offset_mode: i32,
    pub weight_interp: i32,
    pub points: Vec<MaskSplinePoint>,
    pub parent: MaskParent,
}

#[derive(Clone, Debug)]
pub struct MaskLayer {
    pub name: String,
    pub splines: Vec<MaskSpline>,
    pub act_spline: Option<usize>,
    /// (spline index, point index) of the active point.
    pub act_point: Option<(usize, usize)>,
    pub alpha: f32,
    pub blend: i32,
    pub blend_flag: i32,
    pub falloff: i32,
    pub fill_solver: i32,
    pub flag: i32,
    pub visibility_flag: i32,
    /// Recorded layer-shape animation bookkeeping.
    pub shape_changed_adds: u32,
    pub shape_changed_removes: u32,
}

impl MaskLayer {
    pub fn new(name: &str) -> Self {
        // Defaults from BKE_mask_layer_new.
        Self {
            name: name.to_string(),
            splines: Vec::new(),
            act_spline: None,
            act_point: None,
            alpha: 1.0,
            blend: MASK_BLEND_MERGE_ADD,
            blend_flag: 0,
            falloff: PROP_SMOOTH,
            fill_solver: MASK_FILL_SOLVER_CDT,
            flag: 0,
            visibility_flag: 0,
            shape_changed_adds: 0,
            shape_changed_removes: 0,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Mask {
    pub name: String,
    pub layers: Vec<MaskLayer>,
    pub masklay_act: i32,
    pub sfra: i32,
    pub efra: i32,
    // Recorded live-kernel effects.
    pub notifiers: u32,
    pub id_tag_updates: u32,
    pub select_tag_updates: u32,
    pub geometry_tag_updates: u32,
}

impl Default for Mask {
    fn default() -> Self {
        // BKE_mask_new defaults.
        Self {
            name: "Mask".to_string(),
            layers: Vec::new(),
            masklay_act: 0,
            sfra: 1,
            efra: 100,
            notifiers: 0,
            id_tag_updates: 0,
            select_tag_updates: 0,
            geometry_tag_updates: 0,
        }
    }
}

impl Mask {
    pub fn masklay_tot(&self) -> i32 {
        self.layers.len() as i32
    }
}

// Update callbacks -------------------------------------------------------
pub fn rna_mask_update_data(mask: &mut Mask) {
    mask.notifiers += 1; // NC_MASK | ND_DATA
    mask.id_tag_updates += 1;
}

/// Parent update: tracking evaluation needs a movie clip; the local
/// model only records the resulting data update. When a tracking
/// result is supplied it is stored exactly as upstream stores it
/// (point track: position, corners untouched; plane track: corners
/// copied and position zeroed).
pub fn rna_mask_update_parent(
    mask: &mut Mask,
    parent: &mut MaskParent,
    tracked_position: Option<[f32; 2]>,
    tracked_corners: Option<[[f32; 2]; 4]>,
) {
    if let Some((code, _)) = &parent.id {
        if *code == ID_MC {
            if parent.parent_type == MASK_PARENT_POINT_TRACK {
                if let Some(pos) = tracked_position {
                    parent.parent_orig = pos;
                }
            } else if let Some(corners) = tracked_corners {
                parent.parent_corners_orig = corners;
                parent.parent_orig = [0.0; 2];
            }
        }
    }
    rna_mask_update_data(mask);
}

// MaskParent accessors ---------------------------------------------------
/// RNA struct name for the parent's ID type (`ID_code_to_RNA_type`).
pub fn rna_mask_parent_id_typef(parent: &MaskParent) -> Option<&'static str> {
    if parent.id_type == ID_MC {
        Some("MovieClip")
    } else {
        None
    }
}

/// Setting the ID type clears a now-mismatched ID reference.
pub fn rna_mask_parent_id_type_set(parent: &mut MaskParent, value: i32) {
    parent.id_type = value;
    if let Some((code, _)) = &parent.id {
        if *code != parent.id_type {
            parent.id = None;
        }
    }
}

// Layer accessors --------------------------------------------------------
pub fn rna_mask_layer_active_index_get(mask: &Mask) -> i32 {
    mask.masklay_act
}

pub fn rna_mask_layer_active_index_set(mask: &mut Mask, value: i32) {
    mask.masklay_act = value;
}

/// (min, max, softmin, softmax) for `active_layer_index`.
pub fn rna_mask_layer_active_index_range(mask: &Mask) -> (i32, i32, i32, i32) {
    let max = (mask.masklay_tot() - 1).max(0);
    (0, max, 0, max)
}

fn escape_name(name: &str) -> String {
    let mut out = String::new();
    for ch in name.chars() {
        if ch == '"' || ch == '\\' {
            out.push('\\');
        }
        out.push(ch);
    }
    out
}

pub fn rna_mask_layer_path(layer: &MaskLayer) -> String {
    format!("layers[\"{}\"]", escape_name(&layer.name))
}

pub fn rna_mask_layer_active_get(mask: &Mask) -> Option<usize> {
    if mask.masklay_act >= 0 && (mask.masklay_act as usize) < mask.layers.len() {
        Some(mask.masklay_act as usize)
    } else {
        None
    }
}

pub fn rna_mask_layer_active_set(mask: &mut Mask, layer: Option<usize>) {
    if let Some(index) = layer {
        if index < mask.layers.len() {
            mask.masklay_act = index as i32;
        }
    }
}

/// Rename with the uniqueness rule of `BKE_mask_layer_rename`:
/// collisions get a numeric suffix, length capped at 63 chars
/// (`MAX_NAME - 1` for the 64-byte DNA name field).
pub fn rna_mask_layer_name_set(mask: &mut Mask, layer_index: usize, value: &str) {
    let truncated: String = value.chars().take(63).collect();
    let mut candidate = truncated.clone();
    let mut suffix = 0;
    while mask
        .layers
        .iter()
        .enumerate()
        .any(|(i, l)| i != layer_index && l.name == candidate)
    {
        suffix += 1;
        let tail = format!(".{suffix:03}");
        let keep = 63usize.saturating_sub(tail.len());
        candidate = format!("{}{}", truncated.chars().take(keep).collect::<String>(), tail);
    }
    if let Some(layer) = mask.layers.get_mut(layer_index) {
        layer.name = candidate;
    }
}

pub fn rna_mask_layer_active_spline_get(layer: &MaskLayer) -> Option<usize> {
    layer.act_spline
}

/// Active spline must belong to the layer, otherwise it clears.
pub fn rna_mask_layer_active_spline_set(layer: &mut MaskLayer, spline: Option<usize>) {
    match spline {
        Some(index) if index < layer.splines.len() => layer.act_spline = Some(index),
        _ => layer.act_spline = None,
    }
}

pub fn rna_mask_layer_active_spline_point_get(layer: &MaskLayer) -> Option<(usize, usize)> {
    layer.act_point
}

/// Active point must lie inside one of the layer's splines.
pub fn rna_mask_layer_active_spline_point_set(
    layer: &mut MaskLayer,
    point: Option<(usize, usize)>,
) {
    layer.act_point = None;
    if let Some((spline_index, point_index)) = point {
        if let Some(spline) = layer.splines.get(spline_index) {
            if point_index < spline.points.len() {
                layer.act_point = Some((spline_index, point_index));
            }
        }
    }
}

// Point accessors --------------------------------------------------------
pub fn rna_mask_spline_point_handle1_get(point: &MaskSplinePoint) -> [f32; 2] {
    [point.bezt.vec[0][0], point.bezt.vec[0][1]]
}
pub fn rna_mask_spline_point_handle1_set(point: &mut MaskSplinePoint, values: [f32; 2]) {
    point.bezt.vec[0][0] = values[0];
    point.bezt.vec[0][1] = values[1];
}
pub fn rna_mask_spline_point_handle2_get(point: &MaskSplinePoint) -> [f32; 2] {
    [point.bezt.vec[2][0], point.bezt.vec[2][1]]
}
pub fn rna_mask_spline_point_handle2_set(point: &mut MaskSplinePoint, values: [f32; 2]) {
    point.bezt.vec[2][0] = values[0];
    point.bezt.vec[2][1] = values[1];
}
pub fn rna_mask_spline_point_ctrlpoint_get(point: &MaskSplinePoint) -> [f32; 2] {
    [point.bezt.vec[1][0], point.bezt.vec[1][1]]
}
pub fn rna_mask_spline_point_ctrlpoint_set(point: &mut MaskSplinePoint, values: [f32; 2]) {
    point.bezt.vec[1][0] = values[0];
    point.bezt.vec[1][1] = values[1];
}

/// Locate the spline owning a point, by (layer, spline, point) index.
pub fn mask_spline_from_point(
    mask: &Mask,
    layer_index: usize,
    spline_index: usize,
    point_index: usize,
) -> Option<(usize, usize)> {
    let layer = mask.layers.get(layer_index)?;
    let spline = layer.splines.get(spline_index)?;
    if point_index < spline.points.len() {
        Some((layer_index, spline_index))
    } else {
        None
    }
}

/// Aligned-single handles stay collinear: right handle mirrors the left
/// through the control point.
pub fn mask_point_check_stick(point: &mut MaskSplinePoint) {
    let bezt = &mut point.bezt;
    if bezt.h1 == HD_ALIGN && bezt.h2 == HD_ALIGN {
        for axis in 0..3 {
            bezt.vec[2][axis] = bezt.vec[1][axis] + (bezt.vec[1][axis] - bezt.vec[0][axis]);
        }
    }
}

/// Approximate `BKE_mask_calc_handle_point` for auto/vector handles:
/// vector handles point at the neighbouring control points, auto
/// handles sit a third of the way along the neighbour direction.
fn calc_handle_point(spline: &MaskSpline, point_index: usize) -> ([f32; 2], [f32; 2]) {
    let point = &spline.points[point_index];
    let co = rna_mask_spline_point_ctrlpoint_get(point);
    let cyclic = spline.flag & MASK_SPLINE_CYCLIC != 0;
    let neighbour = |offset: isize| -> [f32; 2] {
        let count = spline.points.len() as isize;
        if count == 0 {
            return co;
        }
        let mut idx = point_index as isize + offset;
        if cyclic {
            idx = idx.rem_euclid(count);
        } else {
            idx = idx.clamp(0, count - 1);
        }
        rna_mask_spline_point_ctrlpoint_get(&spline.points[idx as usize])
    };
    let prev = neighbour(-1);
    let next = neighbour(1);
    let auto = |target: [f32; 2]| {
        [
            co[0] + (target[0] - co[0]) / 3.0,
            co[1] + (target[1] - co[1]) / 3.0,
        ]
    };
    let left = match point.bezt.h1 {
        HD_VECT => prev,
        HD_AUTO => auto(prev),
        _ => rna_mask_spline_point_handle1_get(point),
    };
    let right = match point.bezt.h2 {
        HD_VECT => next,
        HD_AUTO => auto(next),
        _ => rna_mask_spline_point_handle2_get(point),
    };
    (left, right)
}

fn apply_handle_type(
    mask: &mut Mask,
    layer_index: usize,
    spline_index: usize,
    point_index: usize,
) {
    let (left, right) = {
        let spline = &mask.layers[layer_index].splines[spline_index];
        calc_handle_point(spline, point_index)
    };
    let point = &mut mask.layers[layer_index].splines[spline_index].points[point_index];
    mask_point_check_stick(point);
    if point.bezt.h1 == HD_VECT || point.bezt.h1 == HD_AUTO {
        rna_mask_spline_point_handle1_set(point, left);
    }
    if point.bezt.h2 == HD_VECT || point.bezt.h2 == HD_AUTO {
        rna_mask_spline_point_handle2_set(point, right);
    }
}

pub fn rna_mask_spline_point_handle_type_get(point: &MaskSplinePoint) -> i32 {
    point.bezt.h1
}

pub fn rna_mask_spline_point_handle_type_set(
    mask: &mut Mask,
    layer_index: usize,
    spline_index: usize,
    point_index: usize,
    value: i32,
) {
    {
        let point = &mut mask.layers[layer_index].splines[spline_index].points[point_index];
        point.bezt.h1 = value;
        point.bezt.h2 = value;
    }
    apply_handle_type(mask, layer_index, spline_index, point_index);
}

pub fn rna_mask_spline_point_handle_left_type_get(point: &MaskSplinePoint) -> i32 {
    point.bezt.h1
}

pub fn rna_mask_spline_point_handle_left_type_set(
    mask: &mut Mask,
    layer_index: usize,
    spline_index: usize,
    point_index: usize,
    value: i32,
) {
    mask.layers[layer_index].splines[spline_index].points[point_index].bezt.h1 = value;
    apply_handle_type(mask, layer_index, spline_index, point_index);
}

pub fn rna_mask_spline_point_handle_right_type_get(point: &MaskSplinePoint) -> i32 {
    point.bezt.h2
}

pub fn rna_mask_spline_point_handle_right_type_set(
    mask: &mut Mask,
    layer_index: usize,
    spline_index: usize,
    point_index: usize,
    value: i32,
) {
    mask.layers[layer_index].splines[spline_index].points[point_index].bezt.h2 = value;
    apply_handle_type(mask, layer_index, spline_index, point_index);
}

/// Single-handle selection drives both handle flags (stick mode).
pub fn rna_mask_spline_point_handle_single_select_set(
    mask: &mut Mask,
    point: &mut MaskSplinePoint,
    value: bool,
) {
    if value {
        point.bezt.f1 |= SELECT;
        point.bezt.f3 |= SELECT;
    } else {
        point.bezt.f1 &= !SELECT;
        point.bezt.f3 &= !SELECT;
    }
    mask.select_tag_updates += 1; // ID_RECALC_SELECT
    mask.notifiers += 1; // NC_MASK | NA_SELECTED
}

pub fn rna_mask_spline_point_handle_single_select_get(point: &MaskSplinePoint) -> bool {
    (point.bezt.f1 | point.bezt.f3) & SELECT != 0
}

// Frame range ------------------------------------------------------------
pub fn rna_mask_start_frame_set(mask: &mut Mask, value: i32) {
    mask.sfra = value.clamp(MINFRAME, MAXFRAME);
    if mask.sfra >= mask.efra {
        mask.efra = mask.sfra.min(MAXFRAME);
    }
}

pub fn rna_mask_end_frame_set(mask: &mut Mask, value: i32) {
    mask.efra = value.clamp(MINFRAME, MAXFRAME);
    if mask.sfra >= mask.efra {
        mask.sfra = mask.efra.max(MINFRAME);
    }
}

// Collection functions ---------------------------------------------------
/// `layers.new`: appends a layer with a unique name, returns its index.
pub fn rna_mask_layers_new(mask: &mut Mask, name: &str) -> usize {
    let base = if name.is_empty() { "MaskLayer" } else { name };
    mask.layers.push(MaskLayer::new(base));
    let index = mask.layers.len() - 1;
    let wanted = mask.layers[index].name.clone();
    rna_mask_layer_name_set(mask, index, &wanted);
    mask.notifiers += 1; // NC_MASK | NA_EDITED
    index
}

/// `layers.remove`: error when the layer is not in this mask.
pub fn rna_mask_layers_remove(mask: &mut Mask, layer_index: usize) -> Result<(), String> {
    if layer_index >= mask.layers.len() {
        return Err(format!(
            "Mask layer '{}' not found in mask '{}'",
            layer_index, mask.name
        ));
    }
    mask.layers.remove(layer_index);
    if mask.masklay_act as usize >= mask.layers.len() && !mask.layers.is_empty() {
        mask.masklay_act = mask.layers.len() as i32 - 1;
    }
    mask.notifiers += 1;
    Ok(())
}

pub fn rna_mask_layers_clear(mask: &mut Mask) {
    mask.layers.clear();
    mask.notifiers += 1;
}

/// `splines.new`: appends an empty spline, returns its index.
pub fn rna_mask_layer_spline_new(mask: &mut Mask, layer_index: usize) -> usize {
    let layer = &mut mask.layers[layer_index];
    layer.splines.push(MaskSpline::default());
    let index = layer.splines.len() - 1;
    mask.notifiers += 1;
    index
}

/// `splines.remove`: error when the layer does not contain the spline.
pub fn rna_mask_layer_spline_remove(
    mask: &mut Mask,
    layer_index: usize,
    spline_index: usize,
) -> Result<(), String> {
    let layer = &mut mask.layers[layer_index];
    if spline_index >= layer.splines.len() {
        return Err(format!(
            "Mask layer '{}' does not contain spline given",
            layer.name
        ));
    }
    layer.splines.remove(spline_index);
    if layer.act_spline == Some(spline_index) {
        layer.act_spline = None;
    }
    mask.geometry_tag_updates += 1; // ID_RECALC_GEOMETRY
    Ok(())
}

/// `points.add`: appends `count` aligned points (no-op for count <= 0),
/// preserving the active point; parent info is initialised per point.
pub fn rna_mask_spline_points_add(
    mask: &mut Mask,
    layer_index: usize,
    spline_index: usize,
    count: i32,
) -> Result<(), String> {
    if count <= 0 {
        return Ok(());
    }
    let layer = mask
        .layers
        .get_mut(layer_index)
        .ok_or_else(|| "No layer found for the spline".to_string())?;
    if spline_index >= layer.splines.len() {
        return Err("No layer found for the spline".to_string());
    }
    for _ in 0..count {
        let mut point = MaskSplinePoint::default();
        point.bezt.h1 = HD_ALIGN;
        point.bezt.h2 = HD_ALIGN;
        point.parent = MaskParent::default();
        layer.splines[spline_index].points.push(point);
        layer.shape_changed_adds += 1;
    }
    mask.notifiers += 1; // NC_MASK | ND_DATA
    mask.id_tag_updates += 1;
    Ok(())
}

/// `points.remove`: error reports mirror upstream; the active point is
/// cleared when removed and shifted when after the removed point.
pub fn rna_mask_spline_point_remove(
    mask: &mut Mask,
    layer_index: usize,
    spline_index: usize,
    point_index: usize,
) -> Result<(), String> {
    let layer = mask
        .layers
        .get_mut(layer_index)
        .ok_or_else(|| "Mask layer not found for given spline".to_string())?;
    if spline_index >= layer.splines.len() {
        return Err("Mask layer not found for given spline".to_string());
    }
    if point_index >= layer.splines[spline_index].points.len() {
        return Err("Point is not found in given spline".to_string());
    }
    layer.splines[spline_index].points.remove(point_index);
    if let Some((act_spline, act_point)) = layer.act_point {
        if act_spline == spline_index {
            if act_point == point_index {
                layer.act_point = None;
            } else if act_point > point_index {
                layer.act_point = Some((act_spline, act_point - 1));
            }
        }
    }
    layer.shape_changed_removes += 1;
    mask.notifiers += 1;
    mask.id_tag_updates += 1;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_mask() -> Mask {
        let mut mask = Mask::default();
        let layer = rna_mask_layers_new(&mut mask, "Layer");
        let spline = rna_mask_layer_spline_new(&mut mask, layer);
        rna_mask_spline_points_add(&mut mask, layer, spline, 2).unwrap();
        mask
    }

    #[test]
    fn metadata_and_enums() {
        assert_eq!(STRUCTS.len(), 9);
        assert_eq!(FUNCTIONS.len(), 7);
        assert_eq!(MASK_LAYER_BLEND_ITEMS[0].value, MASK_BLEND_MERGE_ADD);
        assert_eq!(HANDLE_TYPE_ITEMS[3].value, HD_ALIGN_DOUBLESIDE);
        let alpha = property("MaskLayer", "alpha").unwrap();
        assert_eq!(alpha.soft_range, (0.0, 1.0));
        let fill = property("MaskSpline", "use_fill").unwrap();
        assert!(fill.sdna_negative && fill.flag_bit == MASK_SPLINE_NOFILL);
    }

    #[test]
    fn parent_id_type_clears_mismatch() {
        let mut parent = MaskParent::default();
        parent.id = Some((ID_MC, "clip".to_string()));
        rna_mask_parent_id_type_set(&mut parent, ID_MC);
        assert!(parent.id.is_some());
        rna_mask_parent_id_type_set(&mut parent, 1234);
        assert!(parent.id.is_none());
        assert_eq!(rna_mask_parent_id_typef(&MaskParent::default()), Some("MovieClip"));
    }

    #[test]
    fn layers_active_and_rename() {
        let mut mask = sample_mask();
        rna_mask_layers_new(&mut mask, "Layer");
        assert_eq!(mask.layers[1].name, "Layer.001");
        assert_eq!(rna_mask_layer_active_index_range(&mask), (0, 1, 0, 1));
        rna_mask_layer_active_set(&mut mask, Some(1));
        assert_eq!(rna_mask_layer_active_get(&mask), Some(1));
        assert_eq!(rna_mask_layer_path(&mask.layers[0]), "layers[\"Layer\"]");
        assert!(rna_mask_layers_remove(&mut mask, 9).is_err());
        rna_mask_layers_clear(&mut mask);
        assert!(mask.layers.is_empty());
    }

    #[test]
    fn handle_stick_and_types() {
        let mut mask = sample_mask();
        {
            let point = &mut mask.layers[0].splines[0].points[0];
            rna_mask_spline_point_ctrlpoint_set(point, [0.5, 0.5]);
            rna_mask_spline_point_handle1_set(point, [0.25, 0.5]);
            rna_mask_spline_point_handle2_set(point, [0.9, 0.9]);
        }
        rna_mask_spline_point_handle_type_set(&mut mask, 0, 0, 0, HD_ALIGN);
        let point = &mask.layers[0].splines[0].points[0];
        assert_eq!(rna_mask_spline_point_handle2_get(point), [0.75, 0.5]);
        assert_eq!(rna_mask_spline_point_handle_type_get(point), HD_ALIGN);
    }

    #[test]
    fn frame_range_clamps() {
        let mut mask = Mask::default();
        rna_mask_start_frame_set(&mut mask, 200);
        assert_eq!((mask.sfra, mask.efra), (200, 200));
        rna_mask_end_frame_set(&mut mask, 50);
        assert_eq!((mask.sfra, mask.efra), (50, 50));
        rna_mask_end_frame_set(&mut mask, MAXFRAME + 10);
        assert_eq!(mask.efra, MAXFRAME);
    }

    #[test]
    fn point_add_remove_active_tracking() {
        let mut mask = sample_mask();
        mask.layers[0].act_point = Some((0, 1));
        rna_mask_spline_point_remove(&mut mask, 0, 0, 0).unwrap();
        assert_eq!(mask.layers[0].act_point, Some((0, 0)));
        assert!(rna_mask_spline_point_remove(&mut mask, 0, 0, 5).is_err());
        rna_mask_spline_points_add(&mut mask, 0, 0, 0).unwrap();
        assert_eq!(mask.layers[0].splines[0].points.len(), 1);
    }
}

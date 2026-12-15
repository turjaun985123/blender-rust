//! Grease Pencil editor API: layers, frames, drawing, selection, operators and keymaps.
//!
//! Declaration surface is modelled as definition tables plus
//! substantive logic over stand-in types; host UI/RNA/depsgraph
//! execution is recorded as `HostAction`s for the caller.

pub const ORIGINAL_PATH: &str = "source/blender/editors/include/ED_grease_pencil.hh";
pub const ORIGINAL_LINES: u32 = 1186;
pub const STATUS: &str = "written-partial: layer/frame/selection logic over stand-ins; drawing storage, brush and UI execution recorded as actions";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ReprojectMode {
    Front,
    Side,
    Top,
    View,
    Cursor,
    Surface,
    Keep,
}
impl ReprojectMode {
    pub const ALL: &[ReprojectMode] = &[
        ReprojectMode::Front,
        ReprojectMode::Side,
        ReprojectMode::Top,
        ReprojectMode::View,
        ReprojectMode::Cursor,
        ReprojectMode::Surface,
        ReprojectMode::Keep,
    ];
    pub fn name(self) -> &'static str { match self {
        ReprojectMode::Front => "Front",
        ReprojectMode::Side => "Side",
        ReprojectMode::Top => "Top",
        ReprojectMode::View => "View",
        ReprojectMode::Cursor => "Cursor",
        ReprojectMode::Surface => "Surface",
        ReprojectMode::Keep => "Keep",
    } }
    pub fn from_name(name: &str) -> Option<ReprojectMode> {
        Self::ALL.iter().copied().find(|v| v.name() == name)
    }
    pub fn index(self) -> usize {
        Self::ALL.iter().position(|v| *v == self).unwrap_or(usize::MAX)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DrawingPlacementDepth {
    ObjectOrigin,
    Cursor,
    Surface,
    Stroke,
}
impl DrawingPlacementDepth {
    pub const ALL: &[DrawingPlacementDepth] = &[
        DrawingPlacementDepth::ObjectOrigin,
        DrawingPlacementDepth::Cursor,
        DrawingPlacementDepth::Surface,
        DrawingPlacementDepth::Stroke,
    ];
    pub fn name(self) -> &'static str { match self {
        DrawingPlacementDepth::ObjectOrigin => "ObjectOrigin",
        DrawingPlacementDepth::Cursor => "Cursor",
        DrawingPlacementDepth::Surface => "Surface",
        DrawingPlacementDepth::Stroke => "Stroke",
    } }
    pub fn from_name(name: &str) -> Option<DrawingPlacementDepth> {
        Self::ALL.iter().copied().find(|v| v.name() == name)
    }
    pub fn index(self) -> usize {
        Self::ALL.iter().position(|v| *v == self).unwrap_or(usize::MAX)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DrawingPlacementPlane {
    View,
    Front,
    Side,
    Top,
    Cursor,
}
impl DrawingPlacementPlane {
    pub const ALL: &[DrawingPlacementPlane] = &[
        DrawingPlacementPlane::View,
        DrawingPlacementPlane::Front,
        DrawingPlacementPlane::Side,
        DrawingPlacementPlane::Top,
        DrawingPlacementPlane::Cursor,
    ];
    pub fn name(self) -> &'static str { match self {
        DrawingPlacementPlane::View => "View",
        DrawingPlacementPlane::Front => "Front",
        DrawingPlacementPlane::Side => "Side",
        DrawingPlacementPlane::Top => "Top",
        DrawingPlacementPlane::Cursor => "Cursor",
    } }
    pub fn from_name(name: &str) -> Option<DrawingPlacementPlane> {
        Self::ALL.iter().copied().find(|v| v.name() == name)
    }
    pub fn index(self) -> usize {
        Self::ALL.iter().position(|v| *v == self).unwrap_or(usize::MAX)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FillToolFitMethod {
    None,
    FitToView,
}
impl FillToolFitMethod {
    pub const ALL: &[FillToolFitMethod] = &[
        FillToolFitMethod::None,
        FillToolFitMethod::FitToView,
    ];
    pub fn name(self) -> &'static str { match self {
        FillToolFitMethod::None => "None",
        FillToolFitMethod::FitToView => "FitToView",
    } }
    pub fn from_name(name: &str) -> Option<FillToolFitMethod> {
        Self::ALL.iter().copied().find(|v| v.name() == name)
    }
    pub fn index(self) -> usize {
        Self::ALL.iter().position(|v| *v == self).unwrap_or(usize::MAX)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum InterpolateFlipMode {
    None = 0,
    Flip,
    FlipAuto,
}
impl InterpolateFlipMode {
    pub const ALL: &[InterpolateFlipMode] = &[
        InterpolateFlipMode::None,
        InterpolateFlipMode::Flip,
        InterpolateFlipMode::FlipAuto,
    ];
    pub fn name(self) -> &'static str { match self {
        InterpolateFlipMode::None => "None",
        InterpolateFlipMode::Flip => "Flip",
        InterpolateFlipMode::FlipAuto => "FlipAuto",
    } }
    pub fn from_name(name: &str) -> Option<InterpolateFlipMode> {
        Self::ALL.iter().copied().find(|v| v.name() == name)
    }
    pub fn index(self) -> usize {
        Self::ALL.iter().position(|v| *v == self).unwrap_or(usize::MAX)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum InterpolateLayerMode {
    Active = 0,
    All,
}
impl InterpolateLayerMode {
    pub const ALL: &[InterpolateLayerMode] = &[
        InterpolateLayerMode::Active,
        InterpolateLayerMode::All,
    ];
    pub fn name(self) -> &'static str { match self {
        InterpolateLayerMode::Active => "Active",
        InterpolateLayerMode::All => "All",
    } }
    pub fn from_name(name: &str) -> Option<InterpolateLayerMode> {
        Self::ALL.iter().copied().find(|v| v.name() == name)
    }
    pub fn index(self) -> usize {
        Self::ALL.iter().position(|v| *v == self).unwrap_or(usize::MAX)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Operation {
    Intersect,
    Union,
    Difference,
}
impl Operation {
    pub const ALL: &[Operation] = &[
        Operation::Intersect,
        Operation::Union,
        Operation::Difference,
    ];
    pub fn name(self) -> &'static str { match self {
        Operation::Intersect => "Intersect",
        Operation::Union => "Union",
        Operation::Difference => "Difference",
    } }
    pub fn from_name(name: &str) -> Option<Operation> {
        Self::ALL.iter().copied().find(|v| v.name() == name)
    }
    pub fn index(self) -> usize {
        Self::ALL.iter().position(|v| *v == self).unwrap_or(usize::MAX)
    }
}

/// Types declared or forward-declared by the header.
pub const DECLARED_TYPES: &[(&str, &str)] = &[
    ("struct", "bContext"),
    ("struct", "BrushColorJitterSettings"),
    ("struct", "BrushGpencilSettings"),
    ("struct", "Main"),
    ("struct", "Object"),
    ("struct", "KeyframeEditData"),
    ("struct", "MDeformVert"),
    ("struct", "wmKeyConfig"),
    ("struct", "wmOperator"),
    ("struct", "GPUOffScreen"),
    ("struct", "ToolSettings"),
    ("struct", "Scene"),
    ("struct", "UndoType"),
    ("struct", "ViewDepths"),
    ("struct", "View3D"),
    ("struct", "ViewContext"),
    ("struct", "BVHTree"),
    ("struct", "GreasePencilLineartModifierData"),
    ("struct", "RV3DMatrixStore"),
    ("class", "RandomNumberGenerator"),
    ("class", "AttrDomain"),
    ("class", "CurvesGeometry"),
    ("class", "DrawingPlacement"),
    ("struct", "ClosestGreasePencilDrawing"),
    ("struct", "KeyframeClipboard"),
    ("struct", "DrawingBufferItem"),
    ("struct", "LayerBufferItem"),
    ("struct", "DrawingInfo"),
    ("struct", "MutableDrawingInfo"),
    ("struct", "PointTransferData"),
    ("struct", "ExtensionData"),
    ("struct", "RegionViewData"),
    ("struct", "Curves2DBVHTree"),
    ("struct", "CurveSegmentsData"),
    ("struct", "CurveBooleanOpParameters"),
    ("struct", "CurveBooleanResult"),
    ("struct", "LineartLimitInfo"),
];

/// One declared function/method: name, original signature text, role.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FunctionSpec {
    pub name: &'static str,
    pub signature: &'static str,
    pub category: &'static str,
}
pub const FUNCTIONS: &[FunctionSpec] = &[
    FunctionSpec { name: "ED_grease_pencil_join_objects_exec", signature: "wmOperatorStatus ED_grease_pencil_join_objects_exec(bContext *C, wmOperator *op)", category: "join" },
    FunctionSpec { name: "ED_operatortypes_grease_pencil", signature: "void ED_operatortypes_grease_pencil()", category: "operator-registration" },
    FunctionSpec { name: "ED_operatortypes_grease_pencil_draw", signature: "void ED_operatortypes_grease_pencil_draw()", category: "operator-registration" },
    FunctionSpec { name: "ED_operatortypes_grease_pencil_frames", signature: "void ED_operatortypes_grease_pencil_frames()", category: "operator-registration" },
    FunctionSpec { name: "ED_operatortypes_grease_pencil_layers", signature: "void ED_operatortypes_grease_pencil_layers()", category: "operator-registration" },
    FunctionSpec { name: "ED_operatortypes_grease_pencil_select", signature: "void ED_operatortypes_grease_pencil_select()", category: "operator-registration" },
    FunctionSpec { name: "ED_operatortypes_grease_pencil_edit", signature: "void ED_operatortypes_grease_pencil_edit()", category: "operator-registration" },
    FunctionSpec { name: "ED_operatortypes_grease_pencil_join", signature: "void ED_operatortypes_grease_pencil_join()", category: "operator-registration" },
    FunctionSpec { name: "ED_operatortypes_grease_pencil_material", signature: "void ED_operatortypes_grease_pencil_material()", category: "operator-registration" },
    FunctionSpec { name: "ED_operatortypes_grease_pencil_modes", signature: "void ED_operatortypes_grease_pencil_modes()", category: "operator-registration" },
    FunctionSpec { name: "ED_operatortypes_grease_pencil_pen", signature: "void ED_operatortypes_grease_pencil_pen()", category: "operator-registration" },
    FunctionSpec { name: "ED_operatortypes_grease_pencil_primitives", signature: "void ED_operatortypes_grease_pencil_primitives()", category: "operator-registration" },
    FunctionSpec { name: "ED_operatortypes_grease_pencil_weight_paint", signature: "void ED_operatortypes_grease_pencil_weight_paint()", category: "operator-registration" },
    FunctionSpec { name: "ED_operatortypes_grease_pencil_vertex_paint", signature: "void ED_operatortypes_grease_pencil_vertex_paint()", category: "operator-registration" },
    FunctionSpec { name: "ED_operatortypes_grease_pencil_interpolate", signature: "void ED_operatortypes_grease_pencil_interpolate()", category: "operator-registration" },
    FunctionSpec { name: "ED_operatortypes_grease_pencil_lineart", signature: "void ED_operatortypes_grease_pencil_lineart()", category: "operator-registration" },
    FunctionSpec { name: "ED_operatortypes_grease_pencil_trace", signature: "void ED_operatortypes_grease_pencil_trace()", category: "operator-registration" },
    FunctionSpec { name: "ED_operatortypes_grease_pencil_bake_animation", signature: "void ED_operatortypes_grease_pencil_bake_animation()", category: "operator-registration" },
    FunctionSpec { name: "ED_operatormacros_grease_pencil", signature: "void ED_operatormacros_grease_pencil()", category: "operator-registration" },
    FunctionSpec { name: "ED_keymap_grease_pencil", signature: "void ED_keymap_grease_pencil(wmKeyConfig *keyconf)", category: "keymap-registration" },
    FunctionSpec { name: "ED_primitivetool_modal_keymap", signature: "void ED_primitivetool_modal_keymap(wmKeyConfig *keyconf)", category: "keymap-registration" },
    FunctionSpec { name: "ED_filltool_modal_keymap", signature: "void ED_filltool_modal_keymap(wmKeyConfig *keyconf)", category: "keymap-registration" },
    FunctionSpec { name: "ED_interpolatetool_modal_keymap", signature: "void ED_interpolatetool_modal_keymap(wmKeyConfig *keyconf)", category: "keymap-registration" },
    FunctionSpec { name: "ED_grease_pencil_pentool_modal_keymap", signature: "void ED_grease_pencil_pentool_modal_keymap(wmKeyConfig *keyconf)", category: "keymap-registration" },
    FunctionSpec { name: "GREASE_PENCIL_OT_stroke_trim", signature: "void GREASE_PENCIL_OT_stroke_trim(wmOperatorType *ot)", category: "editor" },
    FunctionSpec { name: "GREASE_PENCIL_OT_stroke_carver", signature: "void GREASE_PENCIL_OT_stroke_carver(wmOperatorType *ot)", category: "editor" },
    FunctionSpec { name: "ED_undosys_type_grease_pencil", signature: "void ED_undosys_type_grease_pencil(UndoType *ut)", category: "undo" },
    FunctionSpec { name: "ED_grease_pencil_edit_selection_domain_get", signature: "bke::AttrDomain ED_grease_pencil_edit_selection_domain_get(const ToolSettings *tool_settings)", category: "selection" },
    FunctionSpec { name: "ED_grease_pencil_sculpt_selection_domain_get", signature: "bke::AttrDomain ED_grease_pencil_sculpt_selection_domain_get(const ToolSettings *tool_settings)", category: "selection" },
    FunctionSpec { name: "ED_grease_pencil_vertex_selection_domain_get", signature: "bke::AttrDomain ED_grease_pencil_vertex_selection_domain_get(const ToolSettings *tool_settings)", category: "selection" },
    FunctionSpec { name: "ED_grease_pencil_selection_domain_get", signature: "bke::AttrDomain ED_grease_pencil_selection_domain_get(const ToolSettings *tool_settings, const Object *object)", category: "selection" },
    FunctionSpec { name: "ED_grease_pencil_any_vertex_mask_selection", signature: "bool ED_grease_pencil_any_vertex_mask_selection(const ToolSettings *tool_settings)", category: "selection" },
    FunctionSpec { name: "ED_grease_pencil_edit_segment_selection_enabled", signature: "bool ED_grease_pencil_edit_segment_selection_enabled(const ToolSettings *tool_settings)", category: "selection" },
    FunctionSpec { name: "ED_grease_pencil_sculpt_segment_selection_enabled", signature: "bool ED_grease_pencil_sculpt_segment_selection_enabled(const ToolSettings *tool_settings)", category: "selection" },
    FunctionSpec { name: "ED_grease_pencil_vertex_segment_selection_enabled", signature: "bool ED_grease_pencil_vertex_segment_selection_enabled(const ToolSettings *tool_settings)", category: "selection" },
    FunctionSpec { name: "ED_grease_pencil_segment_selection_enabled", signature: "bool ED_grease_pencil_segment_selection_enabled(const ToolSettings *tool_settings, const Object *object)", category: "selection" },
    FunctionSpec { name: "DrawingPlacement", signature: "public: DrawingPlacement()", category: "draw" },
    FunctionSpec { name: "use_project_to_surface", signature: "bool use_project_to_surface()", category: "editor" },
    FunctionSpec { name: "use_project_to_stroke", signature: "bool use_project_to_stroke()", category: "editor" },
    FunctionSpec { name: "cache_viewport_depths", signature: "void cache_viewport_depths(Depsgraph *depsgraph, ARegion *region, View3D *view3d)", category: "editor" },
    FunctionSpec { name: "project_depth", signature: "std::optional<float3> project_depth(float2 co)", category: "editor" },
    FunctionSpec { name: "project", signature: "float3 project(float2 co, bool &clipped)", category: "editor" },
    FunctionSpec { name: "project", signature: "float3 project(float2 co)", category: "editor" },
    FunctionSpec { name: "project", signature: "void project(Span<float2> src, MutableSpan<float3> dst)", category: "editor" },
    FunctionSpec { name: "project_with_shift", signature: "float3 project_with_shift(float2 co)", category: "editor" },
    FunctionSpec { name: "place", signature: "float3 place(float2 co, float depth)", category: "editor" },
    FunctionSpec { name: "reproject", signature: "float3 reproject(float3 pos)", category: "editor" },
    FunctionSpec { name: "reproject", signature: "void reproject(Span<float3> src, MutableSpan<float3> dst)", category: "editor" },
    FunctionSpec { name: "to_world_space", signature: "float4x4 to_world_space()", category: "editor" },
    FunctionSpec { name: "get_depth", signature: "std::optional<float> get_depth(float2 co)", category: "editor" },
    FunctionSpec { name: "try_project_depth", signature: "private: float3 try_project_depth(float2 co)", category: "editor" },
    FunctionSpec { name: "find_closest_greasepencil_drawing_screen_space", signature: "const ClosestGreasePencilDrawing find_closest_greasepencil_drawing_screen_space(const ViewContext &vc, Object *obj, int2 screen_pos, const std::optional<StringRefNull> vertex_group_name, bke::AttrDomain domain)", category: "draw" },
    FunctionSpec { name: "find_closest_editable_greasepencil_drawing_screen_space", signature: "ClosestGreasePencilDrawing find_closest_editable_greasepencil_drawing_screen_space(const ViewContext &vc, Object *obj, int2 screen_pos, const std::optional<StringRefNull> vertex_group_name, bke::AttrDomain domain)", category: "draw" },
    FunctionSpec { name: "set_selected_frames_type", signature: "void set_selected_frames_type(bke::greasepencil::Layer &layer, const eBezTriple_KeyframeType key_type)", category: "selection" },
    FunctionSpec { name: "snap_selected_frames", signature: "bool snap_selected_frames(GreasePencil &grease_pencil, bke::greasepencil::Layer &layer, Scene &scene, const eEditKeyframes_Snap mode)", category: "selection" },
    FunctionSpec { name: "mirror_selected_frames", signature: "bool mirror_selected_frames(GreasePencil &grease_pencil, bke::greasepencil::Layer &layer, Scene &scene, const eEditKeyframes_Mirror mode)", category: "selection" },
    FunctionSpec { name: "duplicate_selected_frames", signature: "bool duplicate_selected_frames(GreasePencil &grease_pencil, bke::greasepencil::Layer &layer)", category: "selection" },
    FunctionSpec { name: "remove_all_selected_frames", signature: "bool remove_all_selected_frames(GreasePencil &grease_pencil, bke::greasepencil::Layer &layer)", category: "selection" },
    FunctionSpec { name: "select_layer_channel", signature: "void select_layer_channel(GreasePencil &grease_pencil, bke::greasepencil::Layer *layer)", category: "selection" },
    FunctionSpec { name: "clear", signature: "void clear()", category: "editor" },
    FunctionSpec { name: "max", signature: "std::numeric_limits<int>:: max()", category: "editor" },
    FunctionSpec { name: "min", signature: "std::numeric_limits<int>:: min()", category: "editor" },
    FunctionSpec { name: "grease_pencil_layer_parent_set", signature: "bool grease_pencil_layer_parent_set(bke::greasepencil::Layer &layer, Object *parent, StringRefNull bone, bool keep_transform)", category: "editor" },
    FunctionSpec { name: "grease_pencil_layer_parent_clear", signature: "void grease_pencil_layer_parent_clear(bke::greasepencil::Layer &layer, bool keep_transform)", category: "editor" },
    FunctionSpec { name: "keyframe_clipboard", signature: "KeyframeClipboard & keyframe_clipboard()", category: "editor" },
    FunctionSpec { name: "keyframe_clipboard_free", signature: "void keyframe_clipboard_free()", category: "editor" },
    FunctionSpec { name: "grease_pencil_copy_keyframes", signature: "bool grease_pencil_copy_keyframes(bAnimContext *ac, KeyframeClipboard &clipboard)", category: "editor" },
    FunctionSpec { name: "grease_pencil_paste_keyframes", signature: "bool grease_pencil_paste_keyframes(bAnimContext *ac, const eKeyPasteOffset offset_mode, const eKeyMergeMode merge_mode, const KeyframeClipboard &clipboard)", category: "editor" },
    FunctionSpec { name: "select_frame_at", signature: "bool select_frame_at(bke::greasepencil::Layer &layer, const int frame_number, const eEditKeyframes_Select select_mode)", category: "selection" },
    FunctionSpec { name: "select_frames_at", signature: "void select_frames_at(bke::greasepencil::LayerGroup &layer_group, const int frame_number, const eEditKeyframes_Select select_mode)", category: "selection" },
    FunctionSpec { name: "select_all_frames", signature: "void select_all_frames(bke::greasepencil::Layer &layer, const eEditKeyframes_Select select_mode)", category: "selection" },
    FunctionSpec { name: "select_frames_region", signature: "void select_frames_region(KeyframeEditData *ked, bke::greasepencil::TreeNode &node, const eEditKeyframes_Validate tool, const eEditKeyframes_Select select_mode)", category: "selection" },
    FunctionSpec { name: "select_frames_range", signature: "void select_frames_range(bke::greasepencil::TreeNode &node, const float min, const float max, const eEditKeyframes_Select select_mode)", category: "selection" },
    FunctionSpec { name: "has_any_frame_selected", signature: "bool has_any_frame_selected(const bke::greasepencil::Layer &layer)", category: "selection" },
    FunctionSpec { name: "ensure_active_keyframe", signature: "bool ensure_active_keyframe(const Scene &scene, GreasePencil &grease_pencil, bke::greasepencil::Layer &layer, bool duplicate_previous_key, bool &r_inserted_keyframe)", category: "editor" },
    FunctionSpec { name: "create_keyframe_edit_data_selected_frames_list", signature: "void create_keyframe_edit_data_selected_frames_list(KeyframeEditData *ked, const bke::greasepencil::Layer &layer)", category: "selection" },
    FunctionSpec { name: "grease_pencil_context_poll", signature: "bool grease_pencil_context_poll(bContext *C)", category: "poll" },
    FunctionSpec { name: "active_grease_pencil_poll", signature: "bool active_grease_pencil_poll(bContext *C)", category: "poll" },
    FunctionSpec { name: "active_grease_pencil_material_poll", signature: "bool active_grease_pencil_material_poll(bContext *C)", category: "poll" },
    FunctionSpec { name: "editable_grease_pencil_poll", signature: "bool editable_grease_pencil_poll(bContext *C)", category: "poll" },
    FunctionSpec { name: "editable_grease_pencil_with_region_view3d_poll", signature: "bool editable_grease_pencil_with_region_view3d_poll(bContext *C)", category: "poll" },
    FunctionSpec { name: "active_grease_pencil_layer_poll", signature: "bool active_grease_pencil_layer_poll(bContext *C)", category: "poll" },
    FunctionSpec { name: "active_grease_pencil_layer_group_poll", signature: "bool active_grease_pencil_layer_group_poll(bContext *C)", category: "poll" },
    FunctionSpec { name: "editable_grease_pencil_point_selection_poll", signature: "bool editable_grease_pencil_point_selection_poll(bContext *C)", category: "poll" },
    FunctionSpec { name: "grease_pencil_selection_poll", signature: "bool grease_pencil_selection_poll(bContext *C)", category: "poll" },
    FunctionSpec { name: "grease_pencil_painting_poll", signature: "bool grease_pencil_painting_poll(bContext *C)", category: "poll" },
    FunctionSpec { name: "grease_pencil_edit_poll", signature: "bool grease_pencil_edit_poll(bContext *C)", category: "poll" },
    FunctionSpec { name: "grease_pencil_sculpting_poll", signature: "bool grease_pencil_sculpting_poll(bContext *C)", category: "poll" },
    FunctionSpec { name: "grease_pencil_weight_painting_poll", signature: "bool grease_pencil_weight_painting_poll(bContext *C)", category: "poll" },
    FunctionSpec { name: "grease_pencil_vertex_painting_poll", signature: "bool grease_pencil_vertex_painting_poll(bContext *C)", category: "poll" },
    FunctionSpec { name: "check_brush_needs_new_material", signature: "bool check_brush_needs_new_material(Object *object, const Brush *brush)", category: "editor" },
    FunctionSpec { name: "opacity_from_input_sample", signature: "float opacity_from_input_sample(const float pressure, const Paint &paint, const Brush *brush, const BrushGpencilSettings *settings)", category: "editor" },
    FunctionSpec { name: "radius_from_input_sample", signature: "float radius_from_input_sample(const RegionView3D *rv3d, const ARegion *region, const Paint &paint, const Brush *brush, float pressure, const float3 &location, const float4x4 &to_world, const BrushGpencilSettings *settings)", category: "editor" },
    FunctionSpec { name: "grease_pencil_draw_operator_begin", signature: "bool grease_pencil_draw_operator_begin(bContext *C, wmOperator *op, bool use_duplicate_previous_key)", category: "draw" },
    FunctionSpec { name: "calculate_texture_space", signature: "float4x2 calculate_texture_space(const Scene *scene, const ARegion *region, const float2 &mouse, const DrawingPlacement &placement)", category: "editor" },
    FunctionSpec { name: "retrieve_editable_drawings", signature: "Vector<MutableDrawingInfo> retrieve_editable_drawings(const Scene &scene, GreasePencil &grease_pencil)", category: "draw" },
    FunctionSpec { name: "retrieve_editable_drawings_with_falloff", signature: "Vector<MutableDrawingInfo> retrieve_editable_drawings_with_falloff(const Scene &scene, GreasePencil &grease_pencil)", category: "draw" },
    FunctionSpec { name: "retrieve_editable_drawings_grouped_per_frame", signature: "Array<Vector<MutableDrawingInfo>> retrieve_editable_drawings_grouped_per_frame(const Scene &scene, GreasePencil &grease_pencil)", category: "draw" },
    FunctionSpec { name: "retrieve_editable_drawings_from_layer", signature: "Vector<MutableDrawingInfo> retrieve_editable_drawings_from_layer(const Scene &scene, GreasePencil &grease_pencil, const bke::greasepencil::Layer &layer)", category: "draw" },
    FunctionSpec { name: "retrieve_editable_drawings_from_layer_with_falloff", signature: "Vector<MutableDrawingInfo> retrieve_editable_drawings_from_layer_with_falloff(const Scene &scene, GreasePencil &grease_pencil, const bke::greasepencil::Layer &layer)", category: "draw" },
    FunctionSpec { name: "retrieve_visible_drawings", signature: "Vector<DrawingInfo> retrieve_visible_drawings(const Scene &scene, const GreasePencil &grease_pencil, bool do_onion_skinning)", category: "draw" },
    FunctionSpec { name: "retrieve_editable_strokes", signature: "IndexMask retrieve_editable_strokes(Object &grease_pencil_object, const bke::greasepencil::Drawing &drawing, int layer_index, IndexMaskMemory &memory)", category: "editor" },
    FunctionSpec { name: "retrieve_editable_fill_strokes", signature: "IndexMask retrieve_editable_fill_strokes(Object &grease_pencil_object, const bke::greasepencil::Drawing &drawing, int layer_index, IndexMaskMemory &memory)", category: "editor" },
    FunctionSpec { name: "retrieve_editable_strokes_by_material", signature: "IndexMask retrieve_editable_strokes_by_material(Object &object, const bke::greasepencil::Drawing &drawing, const int mat_i, IndexMaskMemory &memory)", category: "editor" },
    FunctionSpec { name: "retrieve_editable_points", signature: "IndexMask retrieve_editable_points(Object &object, const bke::greasepencil::Drawing &drawing, int layer_index, IndexMaskMemory &memory)", category: "editor" },
    FunctionSpec { name: "retrieve_editable_elements", signature: "IndexMask retrieve_editable_elements(Object &object, const MutableDrawingInfo &info, bke::AttrDomain selection_domain, IndexMaskMemory &memory)", category: "editor" },
    FunctionSpec { name: "retrieve_visible_strokes", signature: "IndexMask retrieve_visible_strokes(Object &grease_pencil_object, const bke::greasepencil::Drawing &drawing, IndexMaskMemory &memory)", category: "editor" },
    FunctionSpec { name: "retrieve_visible_points", signature: "IndexMask retrieve_visible_points(Object &object, const bke::greasepencil::Drawing &drawing, IndexMaskMemory &memory)", category: "editor" },
    FunctionSpec { name: "retrieve_visible_fills", signature: "IndexMask retrieve_visible_fills(Object &object, const bke::greasepencil::Drawing &drawing, IndexMaskMemory &memory)", category: "editor" },
    FunctionSpec { name: "retrieve_visible_bezier_strokes", signature: "IndexMask retrieve_visible_bezier_strokes(Object &object, const bke::greasepencil::Drawing &drawing, IndexMaskMemory &memory)", category: "editor" },
    FunctionSpec { name: "retrieve_visible_bezier_points", signature: "IndexMask retrieve_visible_bezier_points(Object &object, const bke::greasepencil::Drawing &drawing, IndexMaskMemory &memory)", category: "editor" },
    FunctionSpec { name: "view3d_handle_type_or_default", signature: "eHandleDisplay view3d_handle_type_or_default(const View3D *v3d)", category: "editor" },
    FunctionSpec { name: "retrieve_visible_bezier_handle_strokes", signature: "IndexMask retrieve_visible_bezier_handle_strokes(Object &object, const bke::greasepencil::Drawing &drawing, eHandleDisplay handle_display, IndexMaskMemory &memory)", category: "editor" },
    FunctionSpec { name: "retrieve_visible_bezier_handle_points", signature: "IndexMask retrieve_visible_bezier_handle_points(Object &object, const bke::greasepencil::Drawing &drawing, int layer_index, eHandleDisplay handle_display, IndexMaskMemory &memory)", category: "editor" },
    FunctionSpec { name: "retrieve_visible_bezier_handle_elements", signature: "IndexMask retrieve_visible_bezier_handle_elements(Object &object, const bke::greasepencil::Drawing &drawing, int layer_index, bke::AttrDomain selection_domain, eHandleDisplay handle_display, IndexMaskMemory &memory)", category: "editor" },
    FunctionSpec { name: "retrieve_editable_and_selected_strokes", signature: "IndexMask retrieve_editable_and_selected_strokes(Object &grease_pencil_object, const bke::greasepencil::Drawing &drawing, int layer_index, IndexMaskMemory &memory)", category: "selection" },
    FunctionSpec { name: "retrieve_editable_and_selected_fill_strokes", signature: "IndexMask retrieve_editable_and_selected_fill_strokes(Object &grease_pencil_object, const bke::greasepencil::Drawing &drawing, int layer_index, IndexMaskMemory &memory)", category: "selection" },
    FunctionSpec { name: "retrieve_editable_and_selected_points", signature: "IndexMask retrieve_editable_and_selected_points(Object &object, const bke::greasepencil::Drawing &drawing, int layer_index, IndexMaskMemory &memory)", category: "selection" },
    FunctionSpec { name: "retrieve_editable_and_selected_elements", signature: "IndexMask retrieve_editable_and_selected_elements(Object &object, const bke::greasepencil::Drawing &drawing, int layer_index, bke::AttrDomain selection_domain, IndexMaskMemory &memory)", category: "selection" },
    FunctionSpec { name: "retrieve_editable_and_all_selected_points", signature: "IndexMask retrieve_editable_and_all_selected_points(Object &object, const bke::greasepencil::Drawing &drawing, int layer_index, eHandleDisplay handle_display, IndexMaskMemory &memory)", category: "selection" },
    FunctionSpec { name: "has_editable_layer", signature: "bool has_editable_layer(const GreasePencil &grease_pencil)", category: "editor" },
    FunctionSpec { name: "create_blank", signature: "void create_blank(Main &bmain, Object &object, int frame_number)", category: "editor" },
    FunctionSpec { name: "create_stroke", signature: "void create_stroke(Main &bmain, Object &object, const float4x4 &matrix, int frame_number)", category: "editor" },
    FunctionSpec { name: "create_suzanne", signature: "void create_suzanne(Main &bmain, Object &object, const float4x4 &matrix, int frame_number)", category: "editor" },
    FunctionSpec { name: "ramer_douglas_peucker_simplify", signature: "int64_t ramer_douglas_peucker_simplify(IndexRange range, float epsilon, FunctionRef<float(int64_t, int64_t, int64_t)> dist_function, MutableSpan<bool> points_to_delete)", category: "editor" },
    FunctionSpec { name: "polyline_fit_curve", signature: "Array<float2> polyline_fit_curve(Span<float2> points, float error_threshold, const IndexMask &corner_mask)", category: "editor" },
    FunctionSpec { name: "polyline_detect_corners", signature: "IndexMask polyline_detect_corners(Span<float2> points, float radius_min, float radius_max, int samples_max, float angle_threshold, IndexMaskMemory &memory)", category: "editor" },
    FunctionSpec { name: "curves_merge_by_distance", signature: "bke::CurvesGeometry curves_merge_by_distance(const bke::CurvesGeometry &src_curves, const float merge_distance, const IndexMask &selection, const bke::AttributeFilter &attribute_filter)", category: "editor" },
    FunctionSpec { name: "curve_merge_by_distance", signature: "int curve_merge_by_distance(const IndexRange points, const Span<float> distances, const IndexMask &selection, const float merge_distance, MutableSpan<int> r_merge_indices)", category: "editor" },
    FunctionSpec { name: "curves_merge_endpoints_by_distance", signature: "bke::CurvesGeometry curves_merge_endpoints_by_distance(const ARegion &region, const bke::CurvesGeometry &src_curves, const float4x4 &layer_to_world, const float merge_distance, const IndexMask &selection, const bke::AttributeFilter &attribute_filter)", category: "editor" },
    FunctionSpec { name: "is_src_end_point", signature: "bool is_src_end_point()", category: "editor" },
    FunctionSpec { name: "compute_topology_change", signature: "Array<PointTransferData> compute_topology_change(const bke::CurvesGeometry &src, bke::CurvesGeometry &dst, const Span<Vector<PointTransferData>> src_to_dst_points, const bool keep_caps)", category: "editor" },
    FunctionSpec { name: "get_bone_deformed_vertex_group_names", signature: "Set<std::string> get_bone_deformed_vertex_group_names(const Object &object)", category: "editor" },
    FunctionSpec { name: "normalize_vertex_weights", signature: "void normalize_vertex_weights(MDeformVert &dvert, int active_vertex_group, Span<bool> vertex_group_is_locked, Span<bool> vertex_group_is_bone_deformed)", category: "editor" },
    FunctionSpec { name: "add_armature_vertex_groups", signature: "bool add_armature_vertex_groups(Object &object, const Object &armature)", category: "editor" },
    FunctionSpec { name: "add_armature_envelope_weights", signature: "void add_armature_envelope_weights(Scene &scene, Object &object, const Object &ob_armature)", category: "editor" },
    FunctionSpec { name: "add_armature_automatic_weights", signature: "void add_armature_automatic_weights(Scene &scene, Object &object, const Object &ob_armature)", category: "editor" },
    FunctionSpec { name: "clipboard_free", signature: "void clipboard_free()", category: "editor" },
    FunctionSpec { name: "paste_all_strokes_from_clipboard", signature: "IndexRange paste_all_strokes_from_clipboard(Main &bmain, Object &object, const float4x4 &object_to_paste_layer, bool keep_world_transform, bool paste_back, bke::greasepencil::Drawing &drawing)", category: "editor" },
    FunctionSpec { name: "pixel_fill_strokes", signature: "bke::CurvesGeometry pixel_fill_strokes(const ViewContext &view_context, const Brush &brush, const Scene &scene, const bke::greasepencil::Layer &layer, const VArray<bool> &boundary_layers, const Span<DrawingInfo> src_drawings, bool invert, const std::optional<float> opacity_threshold, const float2 &fill_point, const ExtensionData &extensions, FillToolFitMethod fit_method, bool keep_images)", category: "editor" },
    FunctionSpec { name: "delaunay_fill_strokes", signature: "std::optional<bke::CurvesGeometry> delaunay_fill_strokes(const ViewContext &view_context, const Scene &scene, const bke::greasepencil::Layer &layer, const VArray<bool> &boundary_layers, const Span<DrawingInfo> src_drawings, bool invert, std::optional<float> opacity_threshold, bool internal_gaps, float gap_factor, const GroupedSpan<float2> &fill_points)", category: "editor" },
    FunctionSpec { name: "region_init", signature: "RegionViewData region_init(ARegion &region, const int2 &win_size)", category: "editor" },
    FunctionSpec { name: "region_reset", signature: "void region_reset(ARegion &region, const RegionViewData &data)", category: "editor" },
    FunctionSpec { name: "image_render_begin", signature: "GPUOffScreen * image_render_begin(const int2 &win_size)", category: "editor" },
    FunctionSpec { name: "image_render_end", signature: "Image * image_render_end(Main &bmain, GPUOffScreen *buffer)", category: "editor" },
    FunctionSpec { name: "compute_view_matrices", signature: "void compute_view_matrices(const ViewContext &view_context, const Scene &scene, const int2 &win_size, const float2 &zoom, const float2 &offset)", category: "editor" },
    FunctionSpec { name: "set_view_matrix", signature: "void set_view_matrix(const RegionView3D &rv3d)", category: "editor" },
    FunctionSpec { name: "clear_view_matrix", signature: "void clear_view_matrix()", category: "editor" },
    FunctionSpec { name: "set_projection_matrix", signature: "void set_projection_matrix(const RegionView3D &rv3d)", category: "editor" },
    FunctionSpec { name: "clear_projection_matrix", signature: "void clear_projection_matrix()", category: "editor" },
    FunctionSpec { name: "draw_dot", signature: "void draw_dot(const float4x4 &transform, const float3 &position, float point_size, const ColorGeometry4f &color)", category: "draw" },
    FunctionSpec { name: "draw_polyline", signature: "void draw_polyline(const float4x4 &transform, IndexRange indices, Span<float3> positions, const VArray<ColorGeometry4f> &colors, bool cyclic, float line_width)", category: "draw" },
    FunctionSpec { name: "draw_circles", signature: "void draw_circles(const float4x4 &transform, const IndexRange indices, Span<float3> centers, const VArray<float> &radii, const VArray<ColorGeometry4f> &colors, const float2 &viewport_size, const float line_width, const bool fill)", category: "draw" },
    FunctionSpec { name: "draw_lines", signature: "void draw_lines(const float4x4 &transform, IndexRange indices, Span<float3> start_positions, Span<float3> end_positions, const VArray<ColorGeometry4f> &colors, float line_width)", category: "draw" },
    FunctionSpec { name: "draw_grease_pencil_strokes", signature: "void draw_grease_pencil_strokes(const RegionView3D &rv3d, const int2 &win_size, const Object &object, const bke::greasepencil::Drawing &drawing, const float4x4 &transform, const IndexMask &strokes_mask, const VArray<ColorGeometry4f> &colors, bool use_xray, float radius_scale = 1.0f)", category: "draw" },
    FunctionSpec { name: "create_curves_outline", signature: "bke::CurvesGeometry create_curves_outline(const bke::greasepencil::Drawing &drawing, const IndexMask &strokes, const float4x4 &transform, int corner_subdivisions, float outline_radius, float outline_offset, int material_index)", category: "editor" },
    FunctionSpec { name: "selection_update", signature: "bool selection_update(const ViewContext *vc, const eSelectOp sel_op, SelectionUpdateFunc select_operation)", category: "selection" },
    FunctionSpec { name: "build_curves_2d_bvh_from_visible", signature: "Curves2DBVHTree build_curves_2d_bvh_from_visible(const ViewContext &vc, const Object &object, const GreasePencil &grease_pencil, Span<MutableDrawingInfo> drawings, int frame_number)", category: "editor" },
    FunctionSpec { name: "free_curves_2d_bvh_data", signature: "void free_curves_2d_bvh_data(Curves2DBVHTree &data)", category: "editor" },
    FunctionSpec { name: "find_curve_intersections", signature: "void find_curve_intersections(const bke::CurvesGeometry &curves, const IndexMask &curve_mask, const Span<float2> screen_space_positions, const Curves2DBVHTree &tree_data, IndexRange tree_data_range, MutableSpan<bool> r_hits, std::optional<MutableSpan<float>> r_first_intersect_factors, std::optional<MutableSpan<float>> r_last_intersect_factors)", category: "editor" },
    FunctionSpec { name: "find_curve_segments", signature: "CurveSegmentsData find_curve_segments(const bke::CurvesGeometry &curves, const IndexMask &curve_mask, const Span<float2> screen_space_positions, const Curves2DBVHTree &tree_data, IndexRange tree_data_range)", category: "editor" },
    FunctionSpec { name: "apply_mask_as_selection", signature: "bool apply_mask_as_selection(bke::CurvesGeometry &curves, const IndexMask &selection, bke::AttrDomain selection_domain, StringRef attribute_name, eSelectOp sel_op)", category: "selection" },
    FunctionSpec { name: "apply_mask_as_segment_selection", signature: "bool apply_mask_as_segment_selection(bke::CurvesGeometry &curves, const IndexMask &point_selection, StringRef attribute_name, const Curves2DBVHTree &tree_data, IndexRange tree_data_range, eSelectOp sel_op)", category: "selection" },
    FunctionSpec { name: "trim_curve_segments", signature: "bke::CurvesGeometry trim_curve_segments(const bke::CurvesGeometry &src, Span<float2> screen_space_positions, Span<int2> mcoords, const IndexMask &editable_curves, const IndexMask &visible_curves, bool keep_caps)", category: "editor" },
    FunctionSpec { name: "trim_curve_segment_ends", signature: "bke::CurvesGeometry trim_curve_segment_ends(const bke::CurvesGeometry &src, Span<float2> screen_space_positions, const IndexMask &editable_curves, const IndexMask &visible_curves, bool keep_caps)", category: "editor" },
    FunctionSpec { name: "curve_boolean", signature: "CurveBooleanResult curve_boolean(const CurveBooleanOpParameters op_params, const bke::CurvesGeometry &curves, ProjectionFunc project_fn, GroupedSpan<int> shapes, const IndexMask &editable_shapes, const IndexMask &clipping_shapes)", category: "editor" },
    FunctionSpec { name: "project_clipping_points_to_curve_planes", signature: "void project_clipping_points_to_curve_planes(boolean::CurveBooleanResult &result, const Span<float4> curve_planes, const float4x4 &layer_to_world, const ARegion &region, const boolean::ProjectionFunc project_fn)", category: "editor" },
    FunctionSpec { name: "merge_layers", signature: "void merge_layers(const GreasePencil &src_grease_pencil, const Span<Vector<int>> src_layer_indices_by_dst_layer, GreasePencil &dst_grease_pencil)", category: "editor" },
    FunctionSpec { name: "get_lineart_modifier_limits", signature: "void get_lineart_modifier_limits(const Object &ob, LineartLimitInfo &info)", category: "editor" },
    FunctionSpec { name: "set_lineart_modifier_limits", signature: "void set_lineart_modifier_limits(GreasePencilLineartModifierData &lmd, const LineartLimitInfo &info, const bool cache_is_ready)", category: "editor" },
    FunctionSpec { name: "get_first_lineart_modifier", signature: "GreasePencilLineartModifierData * get_first_lineart_modifier(const Object &ob)", category: "editor" },
    FunctionSpec { name: "from_context", signature: "GreasePencil * from_context(bContext &C)", category: "editor" },
    FunctionSpec { name: "ensure_selection_domain", signature: "bool ensure_selection_domain(ToolSettings *ts, Object *object)", category: "selection" },
    FunctionSpec { name: "add_single_curve", signature: "void add_single_curve(bke::greasepencil::Drawing &drawing, const bool at_end)", category: "editor" },
    FunctionSpec { name: "resize_single_curve", signature: "void resize_single_curve(bke::CurvesGeometry &curves, bool at_end, int new_points_num)", category: "editor" },
    FunctionSpec { name: "randomize_radius", signature: "float randomize_radius(const BrushGpencilSettings &settings, float stroke_factor, float distance, float radius, float pressure)", category: "editor" },
    FunctionSpec { name: "randomize_opacity", signature: "float randomize_opacity(const BrushGpencilSettings &settings, float stroke_factor, float distance, float opacity, float pressure)", category: "editor" },
    FunctionSpec { name: "randomize_rotation", signature: "float randomize_rotation(const BrushGpencilSettings &settings, float stroke_factor, float distance, float pressure)", category: "editor" },
    FunctionSpec { name: "randomize_rotation", signature: "float randomize_rotation(const BrushGpencilSettings &settings, RandomNumberGenerator &rng, float stroke_factor, float pressure)", category: "editor" },
    FunctionSpec { name: "randomize_color", signature: "ColorGeometry4f randomize_color(const BrushGpencilSettings &settings, const std::optional<BrushColorJitterSettings> &jitter, float stroke_hue_factor, float stroke_saturation_factor, float stroke_value_factor, float distance, ColorGeometry4f color, float pressure)", category: "editor" },
    FunctionSpec { name: "apply_eval_grease_pencil_data", signature: "void apply_eval_grease_pencil_data(const GreasePencil &eval_grease_pencil, int eval_frame, const IndexMask &orig_layers, GreasePencil &orig_grease_pencil)", category: "editor" },
    FunctionSpec { name: "remove_fill_guides", signature: "bool remove_fill_guides(bke::CurvesGeometry &curves)", category: "editor" },
];

pub fn find_function(name: &str) -> Option<&'static FunctionSpec> {
    FUNCTIONS.iter().find(|f| f.name == name)
}
pub fn functions_in_category(category: &str) -> Vec<&'static FunctionSpec> {
    FUNCTIONS.iter().filter(|f| f.category == category).collect()
}

/// Host-side effect recorded instead of performed (UI/RNA/depsgraph).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HostAction {
    Register(&'static str),
    Notify(&'static str),
    TagUpdate(&'static str),
}
/// Registration entry points declared by this header, as actions.
pub fn registration_actions() -> Vec<HostAction> {
    FUNCTIONS.iter()
        .filter(|f| f.category.ends_with("registration") || f.category == "menu")
        .map(|f| HostAction::Register(f.name))
        .collect()
}

#[derive(Clone, Debug)]
pub struct GpStroke { pub points: Vec<[f32; 3]>, pub selected: Vec<bool>, pub cyclic: bool,
    pub material: usize, pub hardness: f32 }
impl GpStroke {
    pub fn length(&self) -> f32 {
        let mut total = 0.0;
        for w in self.points.windows(2) {
            total += (0..3).map(|i| (w[1][i] - w[0][i]).powi(2)).sum::<f32>().sqrt();
        }
        if self.cyclic && self.points.len() > 2 {
            let (a, b) = (self.points[0], self.points[self.points.len() - 1]);
            total += (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f32>().sqrt();
        }
        total
    }
    pub fn select_all(&mut self, action: i32) {
        for s in &mut self.selected {
            *s = match action { 0 => false, 1 => true, _ => !*s };
        }
    }
    pub fn resample_count(&self, spacing: f32) -> usize {
        if spacing <= 0.0 { return self.points.len(); }
        ((self.length() / spacing).ceil() as usize).max(2)
    }
}
#[derive(Clone, Debug)]
pub struct GpDrawing { pub strokes: Vec<GpStroke> }
impl GpDrawing {
    pub fn selected_strokes(&self) -> Vec<usize> {
        self.strokes.iter().enumerate()
            .filter(|(_, s)| s.selected.iter().any(|x| *x)).map(|(i, _)| i).collect()
    }
    pub fn remove_selected_points(&mut self) -> usize {
        let mut removed = 0;
        for s in &mut self.strokes {
            let before = s.points.len();
            let keep: Vec<usize> = (0..before).filter(|i| !s.selected[*i]).collect();
            s.points = keep.iter().map(|i| s.points[*i]).collect();
            s.selected = vec![false; s.points.len()];
            removed += before - s.points.len();
        }
        self.strokes.retain(|s| !s.points.is_empty());
        removed
    }
}
#[derive(Clone, Debug)]
pub struct GpLayerNode { pub name: String, pub is_group: bool, pub hidden: bool,
    pub locked: bool, pub opacity: f32, pub frame_starts: Vec<i32>,
    pub children: Vec<GpLayerNode> }
impl GpLayerNode {
    pub fn visible_opacity(&self, parent_opacity: f32) -> f32 {
        if self.hidden { 0.0 } else { parent_opacity * self.opacity.clamp(0.0, 1.0) }
    }
    pub fn frame_at(&self, frame: i32) -> Option<i32> {
        self.frame_starts.iter().copied().filter(|f| *f <= frame).max()
    }
    pub fn flatten_names(&self) -> Vec<String> {
        let mut out = vec![self.name.clone()];
        for c in &self.children { out.extend(c.flatten_names()); }
        out
    }
    pub fn editable(&self) -> bool { !self.is_group && !self.hidden && !self.locked }
}
pub fn placement_plane_normal(plane: DrawingPlacementPlane) -> [f32; 3] {
    match plane { DrawingPlacementPlane::Front => [0.0, -1.0, 0.0],
        DrawingPlacementPlane::Side => [1.0, 0.0, 0.0],
        DrawingPlacementPlane::Top => [0.0, 0.0, 1.0],
        DrawingPlacementPlane::View | DrawingPlacementPlane::Cursor => [0.0, 0.0, 1.0] }
}
pub fn interpolate_frame_numbers(from: i32, to: i32, steps: usize) -> Vec<i32> {
    if steps == 0 { return Vec::new(); }
    (1..=steps).map(|i| from + ((to - from) as f32 * i as f32 / (steps + 1) as f32).round() as i32)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn declaration_tables_are_consistent() {
        assert!(!FUNCTIONS.is_empty());
        assert!(find_function("ED_grease_pencil_join_objects_exec").is_some());
        assert!(find_function("__missing__").is_none());
        assert_eq!(ReprojectMode::ALL.len(), 7);
        for v in ReprojectMode::ALL { assert_eq!(ReprojectMode::from_name(v.name()), Some(*v)); }
        assert_eq!(DrawingPlacementDepth::ALL.len(), 4);
        for v in DrawingPlacementDepth::ALL { assert_eq!(DrawingPlacementDepth::from_name(v.name()), Some(*v)); }
        let _ = registration_actions();
    }
}

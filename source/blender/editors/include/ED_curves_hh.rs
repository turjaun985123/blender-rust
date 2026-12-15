//! Curves (hair) editing: selection domains, pen tool, attribute selection and curve operators.
//!
//! Declaration surface is modelled as definition tables plus
//! substantive logic over stand-in types; host UI/RNA/depsgraph
//! execution is recorded as `HostAction`s for the caller.

pub const ORIGINAL_PATH: &str = "source/blender/editors/include/ED_curves.hh";
pub const ORIGINAL_LINES: u32 = 592;
pub const STATUS: &str = "written-partial: selection/attribute logic over stand-ins; geometry storage, pen-tool modal and UI execution recorded as actions";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ElementMode {
    None = 0,
    Point = 1,
    Edge = 2,
    HandleLeft = 3,
    HandleRight = 4,
}
impl ElementMode {
    pub const ALL: &[ElementMode] = &[
        ElementMode::None,
        ElementMode::Point,
        ElementMode::Edge,
        ElementMode::HandleLeft,
        ElementMode::HandleRight,
    ];
    pub fn name(self) -> &'static str { match self {
        ElementMode::None => "None",
        ElementMode::Point => "Point",
        ElementMode::Edge => "Edge",
        ElementMode::HandleLeft => "HandleLeft",
        ElementMode::HandleRight => "HandleRight",
    } }
    pub fn from_name(name: &str) -> Option<ElementMode> {
        Self::ALL.iter().copied().find(|v| v.name() == name)
    }
    pub fn index(self) -> usize {
        Self::ALL.iter().position(|v| *v == self).unwrap_or(usize::MAX)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SetHandleType {
    Free = 0,
    Auto = 1,
    Vector = 2,
    Align = 3,
    Toggle = 4,
}
impl SetHandleType {
    pub const ALL: &[SetHandleType] = &[
        SetHandleType::Free,
        SetHandleType::Auto,
        SetHandleType::Vector,
        SetHandleType::Align,
        SetHandleType::Toggle,
    ];
    pub fn name(self) -> &'static str { match self {
        SetHandleType::Free => "Free",
        SetHandleType::Auto => "Auto",
        SetHandleType::Vector => "Vector",
        SetHandleType::Align => "Align",
        SetHandleType::Toggle => "Toggle",
    } }
    pub fn from_name(name: &str) -> Option<SetHandleType> {
        Self::ALL.iter().copied().find(|v| v.name() == name)
    }
    pub fn index(self) -> usize {
        Self::ALL.iter().position(|v| *v == self).unwrap_or(usize::MAX)
    }
}

/// Types declared or forward-declared by the header.
pub const DECLARED_TYPES: &[(&str, &str)] = &[
    ("struct", "bContext"),
    ("struct", "Curves"),
    ("struct", "UndoType"),
    ("struct", "rcti"),
    ("struct", "TransVertStore"),
    ("struct", "wmKeyConfig"),
    ("struct", "wmOperator"),
    ("struct", "wmKeyMap"),
    ("struct", "EnumPropertyItem"),
    ("class", "AttrDomain"),
    ("struct", "GSpanAttributeWriter"),
    ("struct", "ClosestElement"),
    ("class", "PenToolOperation"),
    ("struct", "FindClosestData"),
];

/// One declared function/method: name, original signature text, role.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FunctionSpec {
    pub name: &'static str,
    pub signature: &'static str,
    pub category: &'static str,
}
pub const FUNCTIONS: &[FunctionSpec] = &[
    FunctionSpec { name: "operatortypes_curves", signature: "void operatortypes_curves()", category: "operator-registration" },
    FunctionSpec { name: "operatormacros_curves", signature: "void operatormacros_curves()", category: "operator-registration" },
    FunctionSpec { name: "undosys_type_register", signature: "void undosys_type_register(UndoType *ut)", category: "undo" },
    FunctionSpec { name: "keymap_curves", signature: "void keymap_curves(wmKeyConfig *keyconf)", category: "keymap-registration" },
    FunctionSpec { name: "ED_operatortypes_curves_pen", signature: "void ED_operatortypes_curves_pen()", category: "operator-registration" },
    FunctionSpec { name: "ED_curves_pentool_modal_keymap", signature: "void ED_curves_pentool_modal_keymap(wmKeyConfig *keyconf)", category: "keymap-registration" },
    FunctionSpec { name: "max", signature: "std::numeric_limits<float>:: max()", category: "editor" },
    FunctionSpec { name: "is_closer", signature: "bool is_closer(const float new_distance_squared, const ElementMode new_element_mode, const float threshold_distance)", category: "editor" },
    FunctionSpec { name: "project", signature: "virtual float3 project(const float2 &screen_co)", category: "editor" },
    FunctionSpec { name: "all_selected_points", signature: "virtual IndexMask all_selected_points(int curves_index, IndexMaskMemory &memory)", category: "selection" },
    FunctionSpec { name: "visible_bezier_handle_points", signature: "virtual IndexMask visible_bezier_handle_points(int curves_index, IndexMaskMemory &memory)", category: "editor" },
    FunctionSpec { name: "editable_curves", signature: "virtual IndexMask editable_curves(int curves_index, IndexMaskMemory &memory)", category: "editor" },
    FunctionSpec { name: "tag_curve_changed", signature: "virtual void tag_curve_changed(int curves_index)", category: "editor" },
    FunctionSpec { name: "get_curves", signature: "virtual bke::CurvesGeometry & get_curves(int curves_index)", category: "editor" },
    FunctionSpec { name: "curves_range", signature: "virtual IndexRange curves_range()", category: "editor" },
    FunctionSpec { name: "single_point_attributes", signature: "virtual void single_point_attributes(bke::CurvesGeometry &curves, int curves_index)", category: "editor" },
    FunctionSpec { name: "can_create_new_curve", signature: "virtual bool can_create_new_curve(wmOperator *op)", category: "editor" },
    FunctionSpec { name: "update_view", signature: "virtual void update_view(bContext *C)", category: "editor" },
    FunctionSpec { name: "initialize", signature: "virtual std::optional<wmOperatorStatus> initialize(bContext *C, wmOperator *op, const wmEvent *event)", category: "editor" },
    FunctionSpec { name: "layer_to_screen", signature: "float2 layer_to_screen(const float4x4 &layer_to_object, const float3 &point)", category: "editor" },
    FunctionSpec { name: "screen_to_layer", signature: "float3 screen_to_layer(const float4x4 &layer_to_world, const float2 &screen_co, const float3 &depth_point_layer)", category: "editor" },
    FunctionSpec { name: "invoke", signature: "wmOperatorStatus invoke(bContext *C, wmOperator *op, const wmEvent *event)", category: "editor" },
    FunctionSpec { name: "modal", signature: "wmOperatorStatus modal(bContext *C, wmOperator *op, const wmEvent *event)", category: "editor" },
    FunctionSpec { name: "pen_tool_common_props", signature: "void pen_tool_common_props(wmOperatorType *ot)", category: "editor" },
    FunctionSpec { name: "ensure_keymap", signature: "wmKeyMap * ensure_keymap(wmKeyConfig *keyconf)", category: "keymap-registration" },
    FunctionSpec { name: "get_curves_selection_attribute_names", signature: "Span<StringRef> get_curves_selection_attribute_names(const bke::CurvesGeometry &curves)", category: "selection" },
    FunctionSpec { name: "get_curves_positions_for_write", signature: "Vector<MutableSpan<float3>> get_curves_positions_for_write(bke::CurvesGeometry &curves)", category: "editor" },
    FunctionSpec { name: "get_curves_positions", signature: "Vector<Span<float3>> get_curves_positions(const bke::CurvesGeometry &curves)", category: "editor" },
    FunctionSpec { name: "get_curves_all_selection_attribute_names", signature: "Span<StringRef> get_curves_all_selection_attribute_names()", category: "selection" },
    FunctionSpec { name: "get_curves_bezier_selection_attribute_names", signature: "Span<StringRef> get_curves_bezier_selection_attribute_names(const bke::CurvesGeometry &curves)", category: "selection" },
    FunctionSpec { name: "remove_selection_attributes", signature: "void remove_selection_attributes(bke::MutableAttributeAccessor &attributes, Span<StringRef> selection_attribute_names = get_curves_all_selection_attribute_names())", category: "selection" },
    FunctionSpec { name: "get_selection_attribute_positions", signature: "std::optional<Span<float3>> get_selection_attribute_positions(const bke::crazyspace::GeometryDeformation &deformation, StringRef attribute_name)", category: "selection" },
    FunctionSpec { name: "foreach_selectable_point_range", signature: "void foreach_selectable_point_range(const bke::CurvesGeometry &curves, const bke::crazyspace::GeometryDeformation &deformation, eHandleDisplay handle_display, SelectionRangeFn range_consumer)", category: "selection" },
    FunctionSpec { name: "foreach_selectable_curve_range", signature: "void foreach_selectable_curve_range(const bke::CurvesGeometry &curves, const bke::crazyspace::GeometryDeformation &deformation, eHandleDisplay handle_display, SelectionRangeFn range_consumer)", category: "selection" },
    FunctionSpec { name: "object_has_editable_curves", signature: "bool object_has_editable_curves(const Main &bmain, const Object &object)", category: "editor" },
    FunctionSpec { name: "primitive_random_sphere", signature: "bke::CurvesGeometry primitive_random_sphere(int curves_size, int points_per_curve)", category: "editor" },
    FunctionSpec { name: "get_unique_editable_curves", signature: "VectorSet<Curves *> get_unique_editable_curves(const bContext &C)", category: "editor" },
    FunctionSpec { name: "ensure_surface_deformation_node_exists", signature: "void ensure_surface_deformation_node_exists(bContext &C, Object &curves_ob)", category: "editor" },
    FunctionSpec { name: "transverts_from_curves_positions_create", signature: "void transverts_from_curves_positions_create(bke::CurvesGeometry &curves, TransVertStore *tvs, const bool skip_handles)", category: "editor" },
    FunctionSpec { name: "transverts_update_curves", signature: "void transverts_update_curves(bke::CurvesGeometry &curves, const TransVertStore *tvs, bool skip_handles)", category: "editor" },
    FunctionSpec { name: "editable_curves_with_surface_poll", signature: "bool editable_curves_with_surface_poll(bContext *C)", category: "poll" },
    FunctionSpec { name: "editable_curves_in_edit_mode_poll", signature: "bool editable_curves_in_edit_mode_poll(bContext *C)", category: "poll" },
    FunctionSpec { name: "curves_with_surface_poll", signature: "bool curves_with_surface_poll(bContext *C)", category: "poll" },
    FunctionSpec { name: "editable_curves_poll", signature: "bool editable_curves_poll(bContext *C)", category: "poll" },
    FunctionSpec { name: "curves_poll", signature: "bool curves_poll(bContext *C)", category: "poll" },
    FunctionSpec { name: "CURVES_OT_attribute_set", signature: "void CURVES_OT_attribute_set(wmOperatorType *ot)", category: "editor" },
    FunctionSpec { name: "CURVES_OT_draw", signature: "void CURVES_OT_draw(wmOperatorType *ot)", category: "draw" },
    FunctionSpec { name: "CURVES_OT_extrude", signature: "void CURVES_OT_extrude(wmOperatorType *ot)", category: "editor" },
    FunctionSpec { name: "CURVES_OT_select_linked_pick", signature: "void CURVES_OT_select_linked_pick(wmOperatorType *ot)", category: "selection" },
    FunctionSpec { name: "CURVES_OT_separate", signature: "void CURVES_OT_separate(wmOperatorType *ot)", category: "editor" },
    FunctionSpec { name: "end_points", signature: "IndexMask end_points(const bke::CurvesGeometry &curves, int amount_start, int amount_end, bool inverted, IndexMaskMemory &memory)", category: "editor" },
    FunctionSpec { name: "end_points", signature: "IndexMask end_points(const bke::CurvesGeometry &curves, const IndexMask &curves_mask, int amount_start, int amount_end, bool inverted, IndexMaskMemory &memory)", category: "editor" },
    FunctionSpec { name: "fill_selection_false", signature: "void fill_selection_false(GMutableSpan selection)", category: "selection" },
    FunctionSpec { name: "fill_selection_true", signature: "void fill_selection_true(GMutableSpan selection)", category: "selection" },
    FunctionSpec { name: "fill_selection", signature: "void fill_selection(GMutableSpan selection, bool value)", category: "selection" },
    FunctionSpec { name: "fill_selection_false", signature: "void fill_selection_false(GMutableSpan selection, const IndexMask &mask)", category: "selection" },
    FunctionSpec { name: "fill_selection_true", signature: "void fill_selection_true(GMutableSpan selection, const IndexMask &mask)", category: "selection" },
    FunctionSpec { name: "has_anything_selected", signature: "bool has_anything_selected(const bke::CurvesGeometry &curves)", category: "selection" },
    FunctionSpec { name: "has_anything_selected", signature: "bool has_anything_selected(const bke::CurvesGeometry &curves, bke::AttrDomain selection_domain)", category: "selection" },
    FunctionSpec { name: "has_anything_selected", signature: "bool has_anything_selected(const bke::CurvesGeometry &curves, bke::AttrDomain selection_domain, const IndexMask &mask)", category: "selection" },
    FunctionSpec { name: "has_anything_selected", signature: "bool has_anything_selected(GSpan selection)", category: "selection" },
    FunctionSpec { name: "has_anything_selected", signature: "bool has_anything_selected(const VArray<bool> &varray, IndexRange range_to_check)", category: "selection" },
    FunctionSpec { name: "has_anything_selected", signature: "bool has_anything_selected(const VArray<bool> &varray, const IndexMask &indices_to_check)", category: "selection" },
    FunctionSpec { name: "retrieve_selected_curves", signature: "IndexMask retrieve_selected_curves(const bke::CurvesGeometry &curves, LinearAllocator<> &memory)", category: "selection" },
    FunctionSpec { name: "retrieve_selected_curves", signature: "IndexMask retrieve_selected_curves(const Curves &curves_id, LinearAllocator<> &memory)", category: "selection" },
    FunctionSpec { name: "retrieve_selected_points", signature: "IndexMask retrieve_selected_points(const bke::CurvesGeometry &curves, LinearAllocator<> &memory)", category: "selection" },
    FunctionSpec { name: "retrieve_selected_points", signature: "IndexMask retrieve_selected_points(const Curves &curves_id, LinearAllocator<> &memory)", category: "selection" },
    FunctionSpec { name: "retrieve_selected_points", signature: "IndexMask retrieve_selected_points(const bke::CurvesGeometry &curves, StringRef attribute_name, const IndexMask &bezier_points, LinearAllocator<> &memory)", category: "selection" },
    FunctionSpec { name: "retrieve_all_selected_points", signature: "IndexMask retrieve_all_selected_points(const bke::CurvesGeometry &curves, int handle_display, LinearAllocator<> &memory)", category: "selection" },
    FunctionSpec { name: "ensure_selection_attribute", signature: "bke::GSpanAttributeWriter ensure_selection_attribute(bke::CurvesGeometry &curves, bke::AttrDomain selection_domain, bke::AttrType create_type, StringRef attribute_name = \".selection\")", category: "selection" },
    FunctionSpec { name: "foreach_selection_attribute_writer", signature: "void foreach_selection_attribute_writer(bke::CurvesGeometry &curves, bke::AttrDomain selection_domain, FunctionRef<void(bke::GSpanAttributeWriter &selection)> fn)", category: "selection" },
    FunctionSpec { name: "apply_selection_operation_at_index", signature: "void apply_selection_operation_at_index(GMutableSpan selection, int index, eSelectOp sel_op)", category: "selection" },
    FunctionSpec { name: "select_all", signature: "void select_all(bke::CurvesGeometry &curves, bke::AttrDomain selection_domain, int action)", category: "selection" },
    FunctionSpec { name: "select_all", signature: "void select_all(bke::CurvesGeometry &curves, const IndexMask &mask, bke::AttrDomain selection_domain, int action)", category: "selection" },
    FunctionSpec { name: "select_linked", signature: "void select_linked(bke::CurvesGeometry &curves, const bool unselect = false)", category: "selection" },
    FunctionSpec { name: "select_linked", signature: "void select_linked(bke::CurvesGeometry &curves, const IndexMask &curves_mask, const bool unselect = false)", category: "selection" },
    FunctionSpec { name: "select_alternate", signature: "void select_alternate(bke::CurvesGeometry &curves, const bool deselect_ends)", category: "selection" },
    FunctionSpec { name: "select_alternate", signature: "void select_alternate(bke::CurvesGeometry &curves, const IndexMask &curves_mask, const bool deselect_ends)", category: "selection" },
    FunctionSpec { name: "select_adjacent", signature: "void select_adjacent(bke::CurvesGeometry &curves, bool deselect)", category: "selection" },
    FunctionSpec { name: "select_adjacent", signature: "void select_adjacent(bke::CurvesGeometry &curves, const IndexMask &curves_mask, bool deselect)", category: "selection" },
    FunctionSpec { name: "closest_elem_find_screen_space", signature: "std::optional<FindClosestData> closest_elem_find_screen_space(const ViewContext &vc, OffsetIndices<int> points_by_curve, Span<float3> deformed_positions, const VArray<bool> &cyclic, const float4x4 &projection, const IndexMask &mask, bke::AttrDomain domain, int2 coord, const FindClosestData &initial)", category: "editor" },
    FunctionSpec { name: "select_box", signature: "bool select_box(const ViewContext &vc, bke::CurvesGeometry &curves, const bke::crazyspace::GeometryDeformation &deformation, const float4x4 &projection, const IndexMask &selection_mask, const IndexMask &bezier_mask, bke::AttrDomain selection_domain, const rcti &rect, eSelectOp sel_op)", category: "selection" },
    FunctionSpec { name: "select_lasso", signature: "bool select_lasso(const ViewContext &vc, bke::CurvesGeometry &curves, const bke::crazyspace::GeometryDeformation &deformation, const float4x4 &projection, const IndexMask &selection_mask, const IndexMask &bezier_mask, bke::AttrDomain selection_domain, Span<int2> lasso_coords, eSelectOp sel_op)", category: "selection" },
    FunctionSpec { name: "select_circle", signature: "bool select_circle(const ViewContext &vc, bke::CurvesGeometry &curves, const bke::crazyspace::GeometryDeformation &deformation, const float4x4 &projection, const IndexMask &selection_mask, const IndexMask &bezier_mask, bke::AttrDomain selection_domain, int2 coord, float radius, eSelectOp sel_op)", category: "selection" },
    FunctionSpec { name: "select_adjacent_mask", signature: "IndexMask select_adjacent_mask(const bke::CurvesGeometry &curves, StringRef attribute_name, bool deselect, IndexMaskMemory &memory)", category: "selection" },
    FunctionSpec { name: "select_adjacent_mask", signature: "IndexMask select_adjacent_mask(const bke::CurvesGeometry &curves, const IndexMask &curves_mask, StringRef attribute_name, bool deselect, IndexMaskMemory &memory)", category: "selection" },
    FunctionSpec { name: "select_box_mask", signature: "IndexMask select_box_mask(const ViewContext &vc, const bke::CurvesGeometry &curves, const bke::crazyspace::GeometryDeformation &deformation, const float4x4 &projection, const IndexMask &selection_mask, const IndexMask &bezier_mask, bke::AttrDomain selection_domain, StringRef attribute_name, const rcti &rect, IndexMaskMemory &memory)", category: "selection" },
    FunctionSpec { name: "select_lasso_mask", signature: "IndexMask select_lasso_mask(const ViewContext &vc, const bke::CurvesGeometry &curves, const bke::crazyspace::GeometryDeformation &deformation, const float4x4 &projection, const IndexMask &selection_mask, const IndexMask &bezier_mask, bke::AttrDomain selection_domain, StringRef attribute_name, Span<int2> lasso_coords, IndexMaskMemory &memory)", category: "selection" },
    FunctionSpec { name: "select_circle_mask", signature: "IndexMask select_circle_mask(const ViewContext &vc, const bke::CurvesGeometry &curves, const bke::crazyspace::GeometryDeformation &deformation, const float4x4 &projection, const IndexMask &selection_mask, const IndexMask &bezier_mask, bke::AttrDomain selection_domain, StringRef attribute_name, int2 coord, float radius, IndexMaskMemory &memory)", category: "selection" },
    FunctionSpec { name: "remove_selection", signature: "bool remove_selection(bke::CurvesGeometry &curves, bke::AttrDomain selection_domain)", category: "selection" },
    FunctionSpec { name: "duplicate_points", signature: "void duplicate_points(bke::CurvesGeometry &curves, const IndexMask &mask)", category: "editor" },
    FunctionSpec { name: "duplicate_curves", signature: "void duplicate_curves(bke::CurvesGeometry &curves, const IndexMask &mask)", category: "editor" },
    FunctionSpec { name: "separate_points", signature: "void separate_points(const bke::CurvesGeometry &curves, const IndexMask &points_to_separate, bke::CurvesGeometry &separated, bke::CurvesGeometry &retained)", category: "editor" },
    FunctionSpec { name: "split_points", signature: "bke::CurvesGeometry split_points(const bke::CurvesGeometry &curves, const IndexMask &points_to_split)", category: "editor" },
    FunctionSpec { name: "add_curves", signature: "void add_curves(bke::CurvesGeometry &curves, Span<int> new_sizes)", category: "editor" },
    FunctionSpec { name: "resize_curves", signature: "void resize_curves(bke::CurvesGeometry &curves, const IndexMask &curves_to_resize, Span<int> new_sizes)", category: "editor" },
    FunctionSpec { name: "reorder_curves", signature: "void reorder_curves(bke::CurvesGeometry &curves, Span<int> old_by_new_indices_map)", category: "editor" },
    FunctionSpec { name: "join_objects_exec", signature: "wmOperatorStatus join_objects_exec(bContext *C, wmOperator *op)", category: "join" },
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
pub struct CurveStrand { pub points: Vec<[f32; 3]>, pub point_selected: Vec<bool>,
    pub curve_selected: bool }
impl CurveStrand {
    pub fn has_anything_selected(&self) -> bool {
        self.curve_selected || self.point_selected.iter().any(|s| *s)
    }
    pub fn select_all(&mut self, action: i32) {
        let apply = |old: bool| match action { 0 => false, 1 => true, _ => !old };
        self.curve_selected = apply(self.curve_selected);
        for s in &mut self.point_selected { *s = apply(*s); }
    }
    pub fn select_alternate(&mut self) {
        for (i, s) in self.point_selected.iter_mut().enumerate() { *s = i % 2 == 0; }
    }
    pub fn select_adjacent(&mut self) {
        let old = self.point_selected.clone();
        for i in 0..old.len() {
            self.point_selected[i] = old[i]
                || (i > 0 && old[i - 1]) || (i + 1 < old.len() && old[i + 1]);
        }
    }
    pub fn end_points(&self) -> Option<([f32; 3], [f32; 3])> {
        Some((*self.points.first()?, *self.points.last()?))
    }
}
#[derive(Clone, Debug, Default)]
pub struct CurvesEdit { pub strands: Vec<CurveStrand> }
impl CurvesEdit {
    pub fn selected_points(&self) -> Vec<(usize, usize)> {
        let mut out = Vec::new();
        for (ci, s) in self.strands.iter().enumerate() {
            for (pi, sel) in s.point_selected.iter().enumerate() {
                if *sel || s.curve_selected { out.push((ci, pi)); }
            }
        }
        out
    }
    pub fn remove_selected(&mut self) -> usize {
        let before: usize = self.strands.iter().map(|s| s.points.len()).sum();
        self.strands.retain(|s| !s.curve_selected);
        for s in &mut self.strands {
            let keep: Vec<usize> = (0..s.points.len())
                .filter(|i| !s.point_selected[*i]).collect();
            s.points = keep.iter().map(|i| s.points[*i]).collect();
            s.point_selected = vec![false; s.points.len()];
        }
        self.strands.retain(|s| !s.points.is_empty());
        before - self.strands.iter().map(|s| s.points.len()).sum::<usize>()
    }
    pub fn duplicate_selected_curves(&mut self) -> usize {
        let copies: Vec<CurveStrand> = self.strands.iter()
            .filter(|s| s.curve_selected).cloned().collect();
        let n = copies.len();
        self.strands.extend(copies);
        n
    }
    pub fn closest_point(&self, target: [f32; 3]) -> Option<(usize, usize, f32)> {
        let mut best: Option<(usize, usize, f32)> = None;
        for (ci, s) in self.strands.iter().enumerate() {
            for (pi, p) in s.points.iter().enumerate() {
                let d = (0..3).map(|i| (p[i] - target[i]).powi(2)).sum::<f32>();
                if best.map(|(_, _, bd)| d < bd).unwrap_or(true) { best = Some((ci, pi, d.sqrt())); }
            }
        }
        best
    }
}
pub fn selection_attribute_names(mode: ElementMode) -> &'static [&'static str] {
    match mode {
        ElementMode::Point | ElementMode::Edge => &[".selection"],
        ElementMode::HandleLeft => &["handle_left_selection"],
        ElementMode::HandleRight => &["handle_right_selection"],
        ElementMode::None => &[],
    }
}
pub fn handle_type_after_toggle(current: SetHandleType) -> SetHandleType {
    match current { SetHandleType::Free => SetHandleType::Align,
        SetHandleType::Align => SetHandleType::Free, other => other }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn declaration_tables_are_consistent() {
        assert!(!FUNCTIONS.is_empty());
        assert!(find_function("operatortypes_curves").is_some());
        assert!(find_function("__missing__").is_none());
        assert_eq!(ElementMode::ALL.len(), 5);
        for v in ElementMode::ALL { assert_eq!(ElementMode::from_name(v.name()), Some(*v)); }
        assert_eq!(SetHandleType::ALL.len(), 5);
        for v in SetHandleType::ALL { assert_eq!(SetHandleType::from_name(v.name()), Some(*v)); }
        let _ = registration_actions();
    }
}

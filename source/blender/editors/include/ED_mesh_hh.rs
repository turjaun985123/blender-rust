//! Mesh editing API: edit-mesh lifecycle, selection, UVs, operators and keymaps.
//!
//! Declaration surface is modelled as definition tables plus
//! substantive logic over stand-in types; host UI/RNA/depsgraph
//! execution is recorded as `HostAction`s for the caller.

pub const ORIGINAL_PATH: &str = "source/blender/editors/include/ED_mesh.hh";
pub const ORIGINAL_LINES: u32 = 697;
pub const STATUS: &str = "written-partial: mesh selection/UV logic over stand-ins; BMesh storage, viewport picking and RNA recorded as actions";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum eEditMesh_PreSelPreviewAction {
    PRESELECT_ACTION_TRANSFORM = 1,
    PRESELECT_ACTION_CREATE = 2,
    PRESELECT_ACTION_DELETE = 3,
}
impl eEditMesh_PreSelPreviewAction {
    pub const ALL: &[eEditMesh_PreSelPreviewAction] = &[
        eEditMesh_PreSelPreviewAction::PRESELECT_ACTION_TRANSFORM,
        eEditMesh_PreSelPreviewAction::PRESELECT_ACTION_CREATE,
        eEditMesh_PreSelPreviewAction::PRESELECT_ACTION_DELETE,
    ];
    pub fn name(self) -> &'static str { match self {
        eEditMesh_PreSelPreviewAction::PRESELECT_ACTION_TRANSFORM => "PRESELECT_ACTION_TRANSFORM",
        eEditMesh_PreSelPreviewAction::PRESELECT_ACTION_CREATE => "PRESELECT_ACTION_CREATE",
        eEditMesh_PreSelPreviewAction::PRESELECT_ACTION_DELETE => "PRESELECT_ACTION_DELETE",
    } }
    pub fn from_name(name: &str) -> Option<eEditMesh_PreSelPreviewAction> {
        Self::ALL.iter().copied().find(|v| v.name() == name)
    }
    pub fn index(self) -> usize {
        Self::ALL.iter().position(|v| *v == self).unwrap_or(usize::MAX)
    }
}

/// Preprocessor constants declared by the header (name, value text).
pub const DEFINES: &[(&str, &str)] = &[
    ("ED_MESH_PICK_DEFAULT_VERT_DIST", "25"),
    ("ED_MESH_PICK_DEFAULT_FACE_DIST", "1"),
    ("USE_LOOPSLIDE_HACK", "}  // namespace blender"),
];
pub fn define_value(name: &str) -> Option<&'static str> {
    DEFINES.iter().find(|(n, _)| *n == name).map(|(_, v)| *v)
}
pub const ED_MESH_PICK_DEFAULT_VERT_DIST: i64 = 25;
pub const ED_MESH_PICK_DEFAULT_FACE_DIST: i64 = 1;

/// Types declared or forward-declared by the header.
pub const DECLARED_TYPES: &[(&str, &str)] = &[
    ("struct", "ARegion"),
    ("struct", "BMBVHTree"),
    ("struct", "BMEdge"),
    ("struct", "EditMesh"),
    ("struct", "BMElem"),
    ("struct", "BMFace"),
    ("struct", "BMLoop"),
    ("struct", "BMVert"),
    ("struct", "BMesh"),
    ("struct", "BMeshNormalsUpdate_Params"),
    ("struct", "Base"),
    ("struct", "Depsgraph"),
    ("struct", "KeyBlock"),
    ("struct", "Main"),
    ("struct", "MDeformVert"),
    ("struct", "Mesh"),
    ("struct", "Object"),
    ("struct", "ReportList"),
    ("struct", "Scene"),
    ("struct", "SelectPick_Params"),
    ("struct", "UndoType"),
    ("struct", "UvMapVert"),
    ("struct", "UvVertMap"),
    ("struct", "View3D"),
    ("struct", "ViewContext"),
    ("struct", "bContext"),
    ("struct", "wmKeyConfig"),
    ("struct", "wmOperator"),
    ("struct", "UvElement"),
    ("struct", "UvElementMap"),
    ("struct", "EDBMUpdate_Params"),
    ("struct", "EditMesh_PreSelEdgeRing"),
    ("struct", "EditMesh_PreSelElem"),
    ("struct", "MirrTopoStore_t"),
    ("struct", "BMBackup"),
    ("struct", "NearestMeshParams"),
    ("struct", "NearestMeshHit"),
    ("struct", "NearestMeshResult"),
];

/// One declared function/method: name, original signature text, role.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FunctionSpec {
    pub name: &'static str,
    pub signature: &'static str,
    pub category: &'static str,
}
pub const FUNCTIONS: &[FunctionSpec] = &[
    FunctionSpec { name: "EDBM_verts_mirror_cache_begin_ex", signature: "void EDBM_verts_mirror_cache_begin_ex(EditMesh *em, BMesh *bm, int axis, bool use_self, bool use_select, bool respecthide, bool use_topology, float maxdist, int *r_index)", category: "editor" },
    FunctionSpec { name: "EDBM_verts_mirror_cache_begin", signature: "void EDBM_verts_mirror_cache_begin(EditMesh *em, BMesh *bm, int axis, bool use_self, bool use_select, bool respecthide, bool use_topology)", category: "editor" },
    FunctionSpec { name: "EDBM_verts_mirror_apply", signature: "void EDBM_verts_mirror_apply(EditMesh *em, BMesh *bm, int sel_from, int sel_to)", category: "editor" },
    FunctionSpec { name: "EDBM_verts_mirror_get", signature: "BMVert * EDBM_verts_mirror_get(EditMesh *em, BMesh *bm, BMVert *v)", category: "editor" },
    FunctionSpec { name: "EDBM_verts_mirror_get_edge", signature: "BMEdge * EDBM_verts_mirror_get_edge(EditMesh *em, BMesh *bm, BMEdge *e)", category: "editor" },
    FunctionSpec { name: "EDBM_verts_mirror_get_face", signature: "BMFace * EDBM_verts_mirror_get_face(EditMesh *em, BMesh *bm, BMFace *f)", category: "editor" },
    FunctionSpec { name: "EDBM_verts_mirror_cache_clear", signature: "void EDBM_verts_mirror_cache_clear(EditMesh *em, BMesh *bm, BMVert *v)", category: "editor" },
    FunctionSpec { name: "EDBM_verts_mirror_cache_end", signature: "void EDBM_verts_mirror_cache_end(EditMesh *em)", category: "editor" },
    FunctionSpec { name: "EDBM_mesh_normals_update_ex", signature: "void EDBM_mesh_normals_update_ex(BMesh *bm, const BMeshNormalsUpdate_Params *params)", category: "editor" },
    FunctionSpec { name: "EDBM_mesh_normals_update", signature: "void EDBM_mesh_normals_update(BMesh *bm)", category: "editor" },
    FunctionSpec { name: "EDBM_selectmode_to_scene", signature: "void EDBM_selectmode_to_scene(bContext *C)", category: "selection" },
    FunctionSpec { name: "EDBM_mesh_make", signature: "void EDBM_mesh_make(Object *ob, int select_mode, bool add_key_index)", category: "editor" },
    FunctionSpec { name: "EDBM_mesh_make_from_mesh", signature: "void EDBM_mesh_make_from_mesh(Object *ob, Mesh *src_mesh, int select_mode, bool add_key_index)", category: "editor" },
    FunctionSpec { name: "EDBM_mesh_free_data", signature: "void EDBM_mesh_free_data(EditMesh *em)", category: "editor" },
    FunctionSpec { name: "EDBM_mesh_load_ex", signature: "void EDBM_mesh_load_ex(Main *bmain, Object *ob, bool free_data)", category: "editor" },
    FunctionSpec { name: "EDBM_mesh_load", signature: "void EDBM_mesh_load(Main *bmain, Object *ob)", category: "editor" },
    FunctionSpec { name: "EDBM_select_more", signature: "void EDBM_select_more(BMesh *bm, short selectmode, bool use_face_step)", category: "selection" },
    FunctionSpec { name: "EDBM_select_less", signature: "void EDBM_select_less(BMesh *bm, short selectmode, bool use_face_step)", category: "selection" },
    FunctionSpec { name: "EDBM_selectmode_flush_ex", signature: "void EDBM_selectmode_flush_ex(BMesh *bm, short selectmode)", category: "selection" },
    FunctionSpec { name: "EDBM_selectmode_flush", signature: "void EDBM_selectmode_flush(BMesh *bm, short selectmode)", category: "selection" },
    FunctionSpec { name: "EDBM_select_flush_from_verts", signature: "void EDBM_select_flush_from_verts(BMesh *bm, short selectmode, bool select)", category: "selection" },
    FunctionSpec { name: "EDBM_mesh_hide", signature: "bool EDBM_mesh_hide(BMesh *bm, const short selectmode, bool swap)", category: "editor" },
    FunctionSpec { name: "EDBM_mesh_reveal", signature: "bool EDBM_mesh_reveal(BMesh *bm, const short selectmode, bool select)", category: "editor" },
    FunctionSpec { name: "EDBM_update", signature: "void EDBM_update(Mesh *mesh, const EDBMUpdate_Params *params)", category: "editor" },
    FunctionSpec { name: "EDBM_update_extern", signature: "void EDBM_update_extern(Mesh *mesh, bool do_tessellation, bool is_destructive)", category: "editor" },
    FunctionSpec { name: "BM_uv_element_map_create", signature: "UvElementMap * BM_uv_element_map_create(BMesh *bm, const Scene *scene, bool uv_selected, bool use_winding, bool use_seams, bool do_islands)", category: "editor" },
    FunctionSpec { name: "BM_uv_element_map_free", signature: "void BM_uv_element_map_free(UvElementMap *element_map)", category: "editor" },
    FunctionSpec { name: "BM_uv_element_get", signature: "UvElement * BM_uv_element_get(const UvElementMap *element_map, const BMLoop *l)", category: "editor" },
    FunctionSpec { name: "BM_uv_element_get_head", signature: "UvElement * BM_uv_element_get_head(UvElementMap *element_map, UvElement *child)", category: "editor" },
    FunctionSpec { name: "BM_uv_element_get_unique_index", signature: "int BM_uv_element_get_unique_index(UvElementMap *element_map, UvElement *child)", category: "editor" },
    FunctionSpec { name: "BM_uv_element_map_ensure_head_table", signature: "UvElement ** BM_uv_element_map_ensure_head_table(UvElementMap *element_map)", category: "editor" },
    FunctionSpec { name: "BM_uv_element_map_ensure_unique_index", signature: "int * BM_uv_element_map_ensure_unique_index(UvElementMap *element_map)", category: "editor" },
    FunctionSpec { name: "EDBM_uv_check", signature: "bool EDBM_uv_check(const Mesh *mesh)", category: "editor" },
    FunctionSpec { name: "BM_uv_vert_map_free", signature: "void BM_uv_vert_map_free(UvVertMap *vmap)", category: "editor" },
    FunctionSpec { name: "BM_uv_vert_map_at_index", signature: "UvMapVert * BM_uv_vert_map_at_index(UvVertMap *vmap, unsigned int v)", category: "editor" },
    FunctionSpec { name: "BM_uv_vert_map_create", signature: "UvVertMap * BM_uv_vert_map_create(BMesh *bm, bool use_select, bool respect_hide)", category: "editor" },
    FunctionSpec { name: "EDBM_flag_enable_all", signature: "void EDBM_flag_enable_all(BMesh *bm, char hflag)", category: "editor" },
    FunctionSpec { name: "EDBM_flag_disable_all", signature: "void EDBM_flag_disable_all(BMesh *bm, char hflag)", category: "editor" },
    FunctionSpec { name: "EDBM_uvselect_clear", signature: "bool EDBM_uvselect_clear(BMesh *bm)", category: "selection" },
    FunctionSpec { name: "BMBVH_EdgeVisible", signature: "bool BMBVH_EdgeVisible(const BMBVHTree *tree, const BMEdge *e, const Depsgraph *depsgraph, const ARegion *region, const View3D *v3d, const Object *obedit)", category: "editor" },
    FunctionSpec { name: "EDBM_project_snap_verts", signature: "void EDBM_project_snap_verts(bContext *C, Depsgraph *depsgraph, ARegion *region, Object *obedit)", category: "editor" },
    FunctionSpec { name: "EDBM_automerge", signature: "bool EDBM_automerge(Object *obedit, bool update, char hflag, float dist, bool use_centroid)", category: "editor" },
    FunctionSpec { name: "EDBM_automerge_connected", signature: "bool EDBM_automerge_connected(Object *obedit, bool update, char hflag, float dist)", category: "editor" },
    FunctionSpec { name: "EDBM_automerge_and_split", signature: "bool EDBM_automerge_and_split(Object *obedit, bool split_edges, bool split_faces, bool update, char hflag, float dist)", category: "editor" },
    FunctionSpec { name: "ED_mesh_undosys_type", signature: "void ED_mesh_undosys_type(UndoType *ut)", category: "undo" },
    FunctionSpec { name: "EDBM_select_mirrored", signature: "void EDBM_select_mirrored(EditMesh *em, Mesh *mesh, int axis, bool extend, int *r_totmirr, int *r_totfail)", category: "selection" },
    FunctionSpec { name: "EDBM_vert_find_nearest_ex", signature: "BMVert * EDBM_vert_find_nearest_ex(ViewContext *vc, float *dist_px_manhattan_p, bool use_select_bias, bool use_cycle, Span<Base *> bases, uint *r_base_index)", category: "editor" },
    FunctionSpec { name: "EDBM_vert_find_nearest", signature: "BMVert * EDBM_vert_find_nearest(ViewContext *vc, float *dist_px_manhattan_p)", category: "editor" },
    FunctionSpec { name: "EDBM_edge_find_nearest_ex", signature: "BMEdge * EDBM_edge_find_nearest_ex(ViewContext *vc, float *dist_px_manhattan, float *r_dist_center, bool use_select_bias, bool use_cycle, BMEdge **r_eed_zbuf, Span<Base *> bases, uint *r_base_index)", category: "editor" },
    FunctionSpec { name: "EDBM_edge_find_nearest", signature: "BMEdge * EDBM_edge_find_nearest(ViewContext *vc, float *dist_px_manhattan_p)", category: "editor" },
    FunctionSpec { name: "EDBM_face_find_nearest_ex", signature: "BMFace * EDBM_face_find_nearest_ex(ViewContext *vc, float *dist_px_manhattan, float *r_dist_center, bool use_zbuf_single_px, bool use_select_bias, bool use_cycle, BMFace **r_efa_zbuf, Span<Base *> bases, uint *r_base_index)", category: "editor" },
    FunctionSpec { name: "EDBM_face_find_nearest", signature: "BMFace * EDBM_face_find_nearest(ViewContext *vc, float *dist_px_manhattan_p)", category: "editor" },
    FunctionSpec { name: "EDBM_unified_findnearest", signature: "bool EDBM_unified_findnearest(ViewContext *vc, Span<Base *> bases, int *r_base_index, BMVert **r_eve, BMEdge **r_eed, BMFace **r_efa)", category: "editor" },
    FunctionSpec { name: "EDBM_unified_findnearest_from_raycast", signature: "bool EDBM_unified_findnearest_from_raycast(ViewContext *vc, Span<Base *> bases, bool use_boundary_vertices, bool use_boundary_edges, int *r_base_index_vert, int *r_base_index_edge, int *r_base_index_face, BMVert **r_eve, BMEdge **r_eed, BMFace **r_efa)", category: "editor" },
    FunctionSpec { name: "EDBM_select_pick", signature: "bool EDBM_select_pick(bContext *C, const int mval[2], const SelectPick_Params &params)", category: "selection" },
    FunctionSpec { name: "EDBM_selectmode_set", signature: "void EDBM_selectmode_set(EditMesh *em, BMesh *bm, short selectmode)", category: "selection" },
    FunctionSpec { name: "EDBM_selectmode_convert", signature: "void EDBM_selectmode_convert(BMesh *bm, short selectmode_old, short selectmode_new)", category: "selection" },
    FunctionSpec { name: "EDBM_selectmode_set_multi_ex", signature: "bool EDBM_selectmode_set_multi_ex(Scene *scene, Span<Object *> objects, const short selectmode)", category: "selection" },
    FunctionSpec { name: "EDBM_selectmode_set_multi", signature: "bool EDBM_selectmode_set_multi(bContext *C, short selectmode)", category: "selection" },
    FunctionSpec { name: "EDBM_selectmode_toggle_multi", signature: "bool EDBM_selectmode_toggle_multi(bContext *C, short selectmode_toggle, int action, bool use_extend, bool use_expand)", category: "selection" },
    FunctionSpec { name: "EDBM_selectmode_disable", signature: "bool EDBM_selectmode_disable(Scene *scene, EditMesh *em, BMesh *bm, short selectmode_disable, short selectmode_fallback)", category: "selection" },
    FunctionSpec { name: "EDBM_deselect_by_material", signature: "bool EDBM_deselect_by_material(BMesh *bm, short index, bool select)", category: "selection" },
    FunctionSpec { name: "EDBM_select_toggle_all", signature: "void EDBM_select_toggle_all(BMesh *bm)", category: "selection" },
    FunctionSpec { name: "EDBM_select_swap", signature: "void EDBM_select_swap(BMesh *bm, short selectmode)", category: "selection" },
    FunctionSpec { name: "EDBM_select_interior_faces", signature: "bool EDBM_select_interior_faces(BMesh *bm)", category: "selection" },
    FunctionSpec { name: "em_setup_viewcontext", signature: "ViewContext em_setup_viewcontext(bContext *C)", category: "editor" },
    FunctionSpec { name: "EDBM_mesh_deselect_all_multi_ex", signature: "bool EDBM_mesh_deselect_all_multi_ex(Span<Base *> bases)", category: "selection" },
    FunctionSpec { name: "EDBM_mesh_deselect_all_multi", signature: "bool EDBM_mesh_deselect_all_multi(bContext *C)", category: "selection" },
    FunctionSpec { name: "EDBM_selectmode_disable_multi_ex", signature: "bool EDBM_selectmode_disable_multi_ex(Scene *scene, Span<Base *> bases, short selectmode_disable, short selectmode_fallback)", category: "selection" },
    FunctionSpec { name: "EDBM_selectmode_disable_multi", signature: "bool EDBM_selectmode_disable_multi(bContext *C, short selectmode_disable, short selectmode_fallback)", category: "selection" },
    FunctionSpec { name: "EDBM_preselect_edgering_create", signature: "EditMesh_PreSelEdgeRing * EDBM_preselect_edgering_create()", category: "selection" },
    FunctionSpec { name: "EDBM_preselect_edgering_destroy", signature: "void EDBM_preselect_edgering_destroy(EditMesh_PreSelEdgeRing *psel)", category: "selection" },
    FunctionSpec { name: "EDBM_preselect_edgering_clear", signature: "void EDBM_preselect_edgering_clear(EditMesh_PreSelEdgeRing *psel)", category: "selection" },
    FunctionSpec { name: "EDBM_preselect_edgering_draw", signature: "void EDBM_preselect_edgering_draw(EditMesh_PreSelEdgeRing *psel, const float matrix[4][4])", category: "selection" },
    FunctionSpec { name: "EDBM_preselect_edgering_update_from_edge", signature: "void EDBM_preselect_edgering_update_from_edge(EditMesh_PreSelEdgeRing *psel, BMesh *bm, BMEdge *eed_start, int previewlines, Span<float3> vert_positions)", category: "selection" },
    FunctionSpec { name: "EDBM_preselect_elem_create", signature: "EditMesh_PreSelElem * EDBM_preselect_elem_create()", category: "selection" },
    FunctionSpec { name: "EDBM_preselect_elem_destroy", signature: "void EDBM_preselect_elem_destroy(EditMesh_PreSelElem *psel)", category: "selection" },
    FunctionSpec { name: "EDBM_preselect_elem_clear", signature: "void EDBM_preselect_elem_clear(EditMesh_PreSelElem *psel)", category: "selection" },
    FunctionSpec { name: "EDBM_preselect_preview_clear", signature: "void EDBM_preselect_preview_clear(EditMesh_PreSelElem *psel)", category: "selection" },
    FunctionSpec { name: "EDBM_preselect_elem_draw", signature: "void EDBM_preselect_elem_draw(EditMesh_PreSelElem *psel, const float matrix[4][4])", category: "selection" },
    FunctionSpec { name: "EDBM_preselect_elem_update_from_single", signature: "void EDBM_preselect_elem_update_from_single(EditMesh_PreSelElem *psel, BMesh *bm, BMElem *ele, Span<float3> vert_positions)", category: "selection" },
    FunctionSpec { name: "EDBM_preselect_elem_update_preview", signature: "void EDBM_preselect_elem_update_preview(EditMesh_PreSelElem *psel, ViewContext *vc, BMesh *bm, BMElem *ele, const int mval[2])", category: "selection" },
    FunctionSpec { name: "EDBM_preselect_action_set", signature: "void EDBM_preselect_action_set(EditMesh_PreSelElem *psel, eEditMesh_PreSelPreviewAction action)", category: "selection" },
    FunctionSpec { name: "EDBM_preselect_action_get", signature: "eEditMesh_PreSelPreviewAction EDBM_preselect_action_get(EditMesh_PreSelElem *psel)", category: "selection" },
    FunctionSpec { name: "EDBM_extrude_edges_indiv", signature: "bool EDBM_extrude_edges_indiv(BMesh *bm, wmOperator *op, char hflag, bool use_normal_flip, short mat_nr)", category: "editor" },
    FunctionSpec { name: "EDBM_smooth_vert", signature: "bool EDBM_smooth_vert(BMesh *bm, wmOperator *op)", category: "editor" },
    FunctionSpec { name: "ED_operatortypes_mesh", signature: "void ED_operatortypes_mesh()", category: "operator-registration" },
    FunctionSpec { name: "ED_operatormacros_mesh", signature: "void ED_operatormacros_mesh()", category: "operator-registration" },
    FunctionSpec { name: "ED_keymap_mesh", signature: "void ED_keymap_mesh(wmKeyConfig *keyconf)", category: "keymap-registration" },
    FunctionSpec { name: "paintface_flush_flags", signature: "void paintface_flush_flags(Depsgraph &depsgraph, Object *ob_orig, bool flush_selection, bool flush_hidden)", category: "editor" },
    FunctionSpec { name: "paintface_mouse_select", signature: "bool paintface_mouse_select(bContext *C, Depsgraph &depsgraph, const int mval[2], const SelectPick_Params &params, Object *ob)", category: "selection" },
    FunctionSpec { name: "paintface_deselect_all_visible", signature: "bool paintface_deselect_all_visible(Depsgraph &depsgraph, Object *ob, int action, bool flush_flags)", category: "selection" },
    FunctionSpec { name: "paintface_select_linked", signature: "void paintface_select_linked(bContext *C, Depsgraph &depsgraph, Object *ob, const int mval[2], bool select)", category: "selection" },
    FunctionSpec { name: "paintface_select_loop", signature: "void paintface_select_loop(bContext *C, Depsgraph &depsgraph, Object *ob, const int mval[2], bool select)", category: "selection" },
    FunctionSpec { name: "paintface_select_more", signature: "void paintface_select_more(Mesh *mesh, bool face_step)", category: "selection" },
    FunctionSpec { name: "paintface_select_less", signature: "void paintface_select_less(Mesh *mesh, bool face_step)", category: "selection" },
    FunctionSpec { name: "paintface_minmax", signature: "bool paintface_minmax(Object *ob, float r_min[3], float r_max[3])", category: "editor" },
    FunctionSpec { name: "paintface_hide", signature: "void paintface_hide(Depsgraph &depsgraph, Object *ob, bool unselected)", category: "editor" },
    FunctionSpec { name: "paintface_reveal", signature: "void paintface_reveal(Depsgraph &depsgraph, Object *ob, bool select)", category: "editor" },
    FunctionSpec { name: "paintvert_deselect_all_visible", signature: "bool paintvert_deselect_all_visible(Object *ob, int action, bool flush_flags)", category: "selection" },
    FunctionSpec { name: "paintvert_select_ungrouped", signature: "void paintvert_select_ungrouped(Object *ob, bool extend, bool flush_flags)", category: "selection" },
    FunctionSpec { name: "paintvert_flush_flags", signature: "void paintvert_flush_flags(Object *ob)", category: "editor" },
    FunctionSpec { name: "paintvert_tag_select_update", signature: "void paintvert_tag_select_update(Object *ob)", category: "selection" },
    FunctionSpec { name: "paintvert_select_loop", signature: "void paintvert_select_loop(bContext *C, Object *ob, const int mval[2], const bool select)", category: "selection" },
    FunctionSpec { name: "paintvert_select_linked", signature: "void paintvert_select_linked(Object *ob)", category: "selection" },
    FunctionSpec { name: "paintvert_select_linked_pick", signature: "void paintvert_select_linked_pick(bContext *C, Object *ob, const int region_coordinates[2], bool select)", category: "selection" },
    FunctionSpec { name: "paintvert_select_more", signature: "void paintvert_select_more(Mesh *mesh, bool face_step)", category: "selection" },
    FunctionSpec { name: "paintvert_select_less", signature: "void paintvert_select_less(Mesh *mesh, bool face_step)", category: "selection" },
    FunctionSpec { name: "paintvert_hide", signature: "void paintvert_hide(Object *ob, bool unselected)", category: "editor" },
    FunctionSpec { name: "paintvert_reveal", signature: "void paintvert_reveal(Object *ob, bool select)", category: "editor" },
    FunctionSpec { name: "ED_mesh_mirrtopo_recalc_check", signature: "bool ED_mesh_mirrtopo_recalc_check(BMesh *bm, Mesh *mesh, MirrTopoStore_t *mesh_topo_store)", category: "editor" },
    FunctionSpec { name: "ED_mesh_mirrtopo_init", signature: "void ED_mesh_mirrtopo_init(BMesh *bm, Mesh *mesh, MirrTopoStore_t *mesh_topo_store, bool skip_bm_vert_array_init)", category: "editor" },
    FunctionSpec { name: "ED_mesh_mirrtopo_free", signature: "void ED_mesh_mirrtopo_free(MirrTopoStore_t *mesh_topo_store)", category: "editor" },
    FunctionSpec { name: "ED_mesh_verts_add", signature: "void ED_mesh_verts_add(Mesh *mesh, ReportList *reports, int count)", category: "editor" },
    FunctionSpec { name: "ED_mesh_edges_add", signature: "void ED_mesh_edges_add(Mesh *mesh, ReportList *reports, int count)", category: "editor" },
    FunctionSpec { name: "ED_mesh_loops_add", signature: "void ED_mesh_loops_add(Mesh *mesh, ReportList *reports, int count)", category: "editor" },
    FunctionSpec { name: "ED_mesh_faces_add", signature: "void ED_mesh_faces_add(Mesh *mesh, ReportList *reports, int count)", category: "editor" },
    FunctionSpec { name: "ED_mesh_verts_remove", signature: "void ED_mesh_verts_remove(Mesh *mesh, ReportList *reports, int count)", category: "editor" },
    FunctionSpec { name: "ED_mesh_edges_remove", signature: "void ED_mesh_edges_remove(Mesh *mesh, ReportList *reports, int count)", category: "editor" },
    FunctionSpec { name: "ED_mesh_loops_remove", signature: "void ED_mesh_loops_remove(Mesh *mesh, ReportList *reports, int count)", category: "editor" },
    FunctionSpec { name: "ED_mesh_faces_remove", signature: "void ED_mesh_faces_remove(Mesh *mesh, ReportList *reports, int count)", category: "editor" },
    FunctionSpec { name: "ED_mesh_geometry_clear", signature: "void ED_mesh_geometry_clear(Mesh *mesh)", category: "editor" },
    FunctionSpec { name: "ED_mesh_uv_map_pin_layer_ensure", signature: "bke::AttributeWriter<bool> ED_mesh_uv_map_pin_layer_ensure(Mesh *mesh, int uv_index)", category: "editor" },
    FunctionSpec { name: "ED_mesh_uv_map_pin_layer_get", signature: "VArray<bool> ED_mesh_uv_map_pin_layer_get(const Mesh *mesh, int uv_index)", category: "editor" },
    FunctionSpec { name: "ED_mesh_uv_ensure", signature: "void ED_mesh_uv_ensure(Mesh *mesh, const char *name)", category: "editor" },
    FunctionSpec { name: "ED_mesh_uv_add", signature: "std::optional<std::string> ED_mesh_uv_add(Mesh *mesh, const char *name, bool active_set, bool do_init, ReportList *reports)", category: "editor" },
    FunctionSpec { name: "ED_mesh_uv_loop_reset", signature: "void ED_mesh_uv_loop_reset(bContext *C, Mesh *mesh)", category: "editor" },
    FunctionSpec { name: "ED_mesh_color_ensure", signature: "bool ED_mesh_color_ensure(Mesh *mesh, const char *name)", category: "editor" },
    FunctionSpec { name: "ED_mesh_color_add", signature: "std::optional<std::string> ED_mesh_color_add(Mesh *mesh, const char *name, bool active_set, bool do_init, ReportList *reports)", category: "editor" },
    FunctionSpec { name: "ED_mesh_report_mirror", signature: "void ED_mesh_report_mirror(ReportList &reports, int totmirr, int totfail)", category: "editor" },
    FunctionSpec { name: "ED_mesh_report_mirror_ex", signature: "void ED_mesh_report_mirror_ex(ReportList &reports, int totmirr, int totfail, char selectmode)", category: "editor" },
    FunctionSpec { name: "ED_mesh_get_edit_shape_key", signature: "KeyBlock * ED_mesh_get_edit_shape_key(const Mesh *me)", category: "editor" },
    FunctionSpec { name: "ED_mesh_context", signature: "Mesh * ED_mesh_context(bContext *C)", category: "editor" },
    FunctionSpec { name: "ED_mesh_split_faces", signature: "void ED_mesh_split_faces(Mesh *mesh)", category: "editor" },
    FunctionSpec { name: "EDBM_redo_state_store", signature: "BMBackup EDBM_redo_state_store(BMesh *bm)", category: "editor" },
    FunctionSpec { name: "EDBM_redo_state_restore", signature: "void EDBM_redo_state_restore(BMBackup *backup, EditMesh *em, BMesh *bm, bool recalc_looptris)", category: "editor" },
    FunctionSpec { name: "EDBM_redo_state_restore_and_free", signature: "void EDBM_redo_state_restore_and_free(BMBackup *backup, EditMesh *em, BMesh *bm, bool recalc_looptris)", category: "editor" },
    FunctionSpec { name: "EDBM_redo_state_free", signature: "void EDBM_redo_state_free(BMBackup *backup)", category: "editor" },
    FunctionSpec { name: "join_objects_exec", signature: "wmOperatorStatus join_objects_exec(bContext *C, wmOperator *op)", category: "join" },
    FunctionSpec { name: "visible_mapped_elements", signature: "IndexMask visible_mapped_elements(Span<int> orig_indices, Span<bool> hide, int eval_num, IndexMaskMemory &memory)", category: "editor" },
    FunctionSpec { name: "mesh_find_nearest_vert", signature: "NearestMeshResult mesh_find_nearest_vert(const ViewContext &vc, const Mesh &mesh, Span<float3> eval_positions, Span<int> vert_orig, const NearestMeshParams &params)", category: "editor" },
    FunctionSpec { name: "ED_mesh_shapes_join_objects_exec", signature: "wmOperatorStatus ED_mesh_shapes_join_objects_exec(bContext *C, bool ensure_keys_exist, bool mirror, ReportList *reports)", category: "join" },
    FunctionSpec { name: "ED_mesh_mirror_spatial_table_begin", signature: "void ED_mesh_mirror_spatial_table_begin(Object *ob, Mesh *mesh_eval)", category: "editor" },
    FunctionSpec { name: "ED_mesh_mirror_spatial_table_end", signature: "void ED_mesh_mirror_spatial_table_end(Object *ob)", category: "editor" },
    FunctionSpec { name: "ED_mesh_mirror_spatial_table_lookup", signature: "int ED_mesh_mirror_spatial_table_lookup(Object *ob, Mesh *mesh_eval, const float co[3])", category: "editor" },
    FunctionSpec { name: "ED_mesh_mirror_topo_table_begin", signature: "void ED_mesh_mirror_topo_table_begin(Object *ob, Mesh *mesh_eval)", category: "editor" },
    FunctionSpec { name: "ED_mesh_mirror_topo_table_end", signature: "void ED_mesh_mirror_topo_table_end(Object *ob)", category: "editor" },
    FunctionSpec { name: "mesh_get_x_mirror_vert", signature: "int mesh_get_x_mirror_vert(Object *ob, Mesh *mesh_eval, int index, bool use_topology)", category: "editor" },
    FunctionSpec { name: "editbmesh_get_x_mirror_vert", signature: "BMVert * editbmesh_get_x_mirror_vert(Object *ob, BMesh *bm, BMVert *eve, const float co[3], int index, bool use_topology)", category: "editor" },
    FunctionSpec { name: "mesh_get_x_mirror_faces", signature: "int * mesh_get_x_mirror_faces(Object *ob, Mesh *mesh_eval)", category: "editor" },
    FunctionSpec { name: "ED_mesh_mirror_get_vert", signature: "int ED_mesh_mirror_get_vert(Object *ob, int index)", category: "editor" },
    FunctionSpec { name: "ED_mesh_pick_vert", signature: "bool ED_mesh_pick_vert(bContext *C, Object *ob, const int mval[2], uint dist_px, bool use_zbuf, uint *r_index)", category: "editor" },
    FunctionSpec { name: "ED_mesh_pick_face", signature: "bool ED_mesh_pick_face(bContext *C, Object *ob, const int mval[2], uint dist_px, uint *r_index)", category: "editor" },
    FunctionSpec { name: "ED_mesh_pick_face_vert", signature: "bool ED_mesh_pick_face_vert(bContext *C, Object *ob, const int mval[2], uint dist_px, uint *r_index)", category: "editor" },
    FunctionSpec { name: "ED_mesh_pick_edge", signature: "bool ED_mesh_pick_edge(bContext *C, Object *ob, const int mval[2], uint dist_px, uint *r_index)", category: "editor" },
    FunctionSpec { name: "ED_mesh_active_dvert_get_em", signature: "MDeformVert * ED_mesh_active_dvert_get_em(Object *ob, BMVert **r_eve)", category: "editor" },
    FunctionSpec { name: "ED_mesh_active_dvert_get_ob", signature: "MDeformVert * ED_mesh_active_dvert_get_ob(Object *ob, int *r_index)", category: "editor" },
    FunctionSpec { name: "ED_mesh_active_dvert_get_only", signature: "MDeformVert * ED_mesh_active_dvert_get_only(Object *ob)", category: "editor" },
    FunctionSpec { name: "EDBM_mesh_stats_multi", signature: "void EDBM_mesh_stats_multi(Span<Object *> objects, int totelem[3], int totelem_sel[3])", category: "editor" },
    FunctionSpec { name: "EDBM_mesh_elem_index_ensure_multi", signature: "void EDBM_mesh_elem_index_ensure_multi(Span<Object *> objects, char htype)", category: "editor" },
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MeshSelectMode { Vertex, Edge, Face }
#[derive(Clone, Debug, Default)]
pub struct EditMeshSelection { pub verts: Vec<bool>, pub edges: Vec<bool>,
    pub faces: Vec<bool>, pub mode: Option<MeshSelectMode> }
impl EditMeshSelection {
    pub fn select_count(&self) -> usize {
        self.verts.iter().chain(&self.edges).chain(&self.faces).filter(|s| **s).count()
    }
    pub fn select_all(&mut self, action: i32) {
        for slot in self.verts.iter_mut().chain(&mut self.edges).chain(&mut self.faces) {
            *slot = match action { 0 => false, 1 => true, _ => !*slot };
        }
    }
    /// Flush vertex selection to edges/faces whose elements are all selected.
    pub fn flush_to_edges_faces(&mut self, edge_verts: &[(usize, usize)],
                                face_verts: &[Vec<usize>]) {
        for (i, (a, b)) in edge_verts.iter().enumerate() {
            if let Some(slot) = self.edges.get_mut(i) {
                *slot = self.verts.get(*a).copied().unwrap_or(false)
                    && self.verts.get(*b).copied().unwrap_or(false);
            }
        }
        for (i, fv) in face_verts.iter().enumerate() {
            if let Some(slot) = self.faces.get_mut(i) {
                *slot = !fv.is_empty()
                    && fv.iter().all(|v| self.verts.get(*v).copied().unwrap_or(false));
            }
        }
    }
    pub fn selected_verts(&self) -> Vec<usize> {
        self.verts.iter().enumerate().filter(|(_, s)| **s).map(|(i, _)| i).collect()
    }
}
pub fn uv_select_count(uv_selected: &[bool], sticky: bool, vert_selected: &[bool],
                       loop_verts: &[usize]) -> usize {
    if sticky {
        loop_verts.iter().filter(|v| vert_selected.get(**v).copied().unwrap_or(false)).count()
    } else { uv_selected.iter().filter(|s| **s).count() }
}
pub fn preselect_action_name(action: eEditMesh_PreSelPreviewAction) -> &'static str {
    match action {
        eEditMesh_PreSelPreviewAction::PRESELECT_ACTION_TRANSFORM => "transform",
        eEditMesh_PreSelPreviewAction::PRESELECT_ACTION_CREATE => "create",
        eEditMesh_PreSelPreviewAction::PRESELECT_ACTION_DELETE => "delete",
    }
}
pub fn mirror_vert_index(positions: &[[f32; 3]], index: usize, axis: usize, tolerance: f32)
    -> Option<usize> {
    let src = positions.get(index)?;
    let mut target = *src; target[axis] = -target[axis];
    positions.iter().enumerate()
        .filter(|(i, _)| *i != index)
        .min_by(|(_, a), (_, b)| {
            let da: f32 = (0..3).map(|i| (a[i] - target[i]).powi(2)).sum();
            let db: f32 = (0..3).map(|i| (b[i] - target[i]).powi(2)).sum();
            da.partial_cmp(&db).unwrap()
        })
        .filter(|(_, p)| (0..3).map(|i| (p[i] - target[i]).powi(2)).sum::<f32>()
            <= tolerance * tolerance)
        .map(|(i, _)| i)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn declaration_tables_are_consistent() {
        assert!(!FUNCTIONS.is_empty());
        assert!(find_function("EDBM_verts_mirror_cache_begin_ex").is_some());
        assert!(find_function("__missing__").is_none());
        assert_eq!(eEditMesh_PreSelPreviewAction::ALL.len(), 3);
        for v in eEditMesh_PreSelPreviewAction::ALL { assert_eq!(eEditMesh_PreSelPreviewAction::from_name(v.name()), Some(*v)); }
        let _ = registration_actions();
    }
}

//! Rust equivalent of 3D viewport drop boxes: poll logic for dragged
//! IDs/assets/paths, snap-cursor preview setup on enter, drop matrix
//! from snap data, copy descriptors feeding operator properties
//! (`session_uid`, name, type), and the registration table. Drag/drop
//! window-manager types and asset import are stand-ins/effects.

pub const ORIGINAL_PATH: &str =
    "source/blender/editors/space_view3d/view3d_dropboxes.cc";
pub const ORIGINAL_LINES: u32 = 760;
pub const STATUS: &str = "written-partial: WM drag/drop, asset import and make-local as stand-ins/effects; polls, snap matrix and registration table implemented";

pub type Vec3 = [f32; 3];
pub type Mat3 = [[f32; 3]; 3];
pub type Mat4 = [[f32; 4]; 4];

/// ID type codes are the two-letter DNA prefixes packed as in `GS()`.
pub const fn id_type(a: u8, b: u8) -> u16 {
    ((a as u16) << 8) | b as u16
}
pub const ID_OB: u16 = id_type(b'O', b'B');
pub const ID_GR: u16 = id_type(b'G', b'R');
pub const ID_MA: u16 = id_type(b'M', b'A');
pub const ID_WO: u16 = id_type(b'W', b'O');
pub const ID_IM: u16 = id_type(b'I', b'M');
pub const ID_NT: u16 = id_type(b'N', b'T');
pub const ID_ME: u16 = id_type(b'M', b'E');
pub const ID_CU: u16 = id_type(b'C', b'U');
pub const ID_MB: u16 = id_type(b'M', b'B');
pub const ID_AR: u16 = id_type(b'A', b'R');
pub const ID_LA: u16 = id_type(b'L', b'A');
pub const ID_CA: u16 = id_type(b'C', b'A');
pub const ID_LT: u16 = id_type(b'L', b'T');
pub const ID_SPK: u16 = id_type(b'S', b'P');
pub const ID_GP: u16 = id_type(b'G', b'P');
pub const ID_PC: u16 = id_type(b'P', b'C');
pub const ID_VO: u16 = id_type(b'V', b'O');

pub const OB_EMPTY: i32 = 0;
pub const OB_CAMERA: i32 = 11;
pub const OB_EMPTY_IMAGE: i32 = 8;
pub const RV3D_CAMOB: i8 = 2;
pub const NTREE_GEOMETRY: i32 = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DragKind { Id, Asset, Path, Other }

#[derive(Clone, Debug, Default)]
pub struct Drag {
    pub kind: DragKind,
    /// Local ID type when dragging an existing ID.
    pub local_id_type: Option<u16>,
    pub local_session_uid: u32,
    pub local_name: String,
    /// Asset ID type when dragging an external asset.
    pub asset_id_type: Option<u16>,
    pub asset_name: String,
    pub asset_dimensions: Option<Vec3>,
    /// Node-tree type from metadata / local tree, for geometry nodes.
    pub node_tree_type: Option<i32>,
    pub will_import_linked: bool,
    pub path: Option<String>,
}

impl Default for DragKind {
    fn default() -> Self { Self::Other }
}

impl Drag {
    pub fn is_id_type(&self, ty: u16) -> bool {
        self.local_id_type == Some(ty) || self.asset_id_type == Some(ty)
    }
    pub fn item_name(&self) -> &str {
        if !self.local_name.is_empty() { &self.local_name }
        else { &self.asset_name }
    }
}

/// Cursor/context facts the polls consult.
#[derive(Clone, Copy, Debug, Default)]
pub struct DropContext {
    /// Pointer is over an overlapping region (sidebar/header/etc.).
    pub over_overlap_region: bool,
    pub object_under_cursor: Option<CursorObject>,
    pub persp: i8,
    pub camera_type: Option<i32>,
}

#[derive(Clone, Copy, Debug)]
pub struct CursorObject {
    pub ob_type: i32,
    pub empty_drawtype: i32,
    pub editable: bool,
    pub override_library: bool,
}

pub fn drop_in_main_region_poll(ctx: &DropContext) -> bool {
    !ctx.over_overlap_region
}

/// ID type of the drag, or 0 when not over the main region / no ID.
pub fn drop_id_type(ctx: &DropContext, drag: &Drag) -> u16 {
    if ctx.over_overlap_region || !drop_in_main_region_poll(ctx) {
        return 0;
    }
    if let Some(ty) = drag.local_id_type { return ty; }
    if let Some(ty) = drag.asset_id_type { return ty; }
    0
}

pub fn drop_id_poll(ctx: &DropContext, drag: &Drag, ty: u16) -> bool {
    drop_in_main_region_poll(ctx) && drag.is_id_type(ty)
}

pub fn ob_drop_poll(ctx: &DropContext, drag: &Drag) -> bool {
    drop_id_poll(ctx, drag, ID_OB)
}
pub fn ob_drop_poll_external_asset(ctx: &DropContext, drag: &Drag) -> bool {
    ob_drop_poll(ctx, drag) && drag.kind == DragKind::Asset
}
pub fn ob_drop_poll_local_id(ctx: &DropContext, drag: &Drag) -> bool {
    ob_drop_poll(ctx, drag) && drag.kind == DragKind::Id
}
pub fn collection_drop_poll(ctx: &DropContext, drag: &Drag) -> bool {
    drop_id_poll(ctx, drag, ID_GR)
}
pub fn collection_drop_poll_local_id(ctx: &DropContext, drag: &Drag)
    -> bool
{
    collection_drop_poll(ctx, drag) && drag.kind == DragKind::Id
}
pub fn collection_drop_poll_external_asset(ctx: &DropContext, drag: &Drag)
    -> bool
{
    collection_drop_poll(ctx, drag) && drag.kind == DragKind::Asset
}

/// Material drops need an editable, non-override object under cursor.
pub fn mat_drop_poll(ctx: &DropContext, drag: &Drag) -> bool {
    if !drop_id_poll(ctx, drag, ID_MA) { return false; }
    match ctx.object_under_cursor {
        Some(ob) => ob.editable && !ob.override_library,
        None => false,
    }
}

pub fn world_drop_poll(ctx: &DropContext, drag: &Drag) -> bool {
    drop_id_poll(ctx, drag, ID_WO)
}

/// ID types that can back a new object instance.
pub fn ob_data_support_id(ty: u16) -> bool {
    matches!(ty, ID_ME | ID_CU | ID_MB | ID_AR | ID_LA | ID_CA | ID_LT
             | ID_SPK | ID_GP | ID_PC | ID_VO)
}

pub fn object_data_drop_poll(ctx: &DropContext, drag: &Drag) -> bool {
    let ty = drop_id_type(ctx, drag);
    ty != 0 && ob_data_support_id(ty)
}

pub fn ima_drop_poll(ctx: &DropContext, drag: &Drag) -> bool {
    !ctx.over_overlap_region && drag.is_id_type(ID_IM)
}

pub fn ima_bg_is_camera_view(ctx: &DropContext) -> bool {
    ctx.persp == RV3D_CAMOB && ctx.camera_type == Some(OB_CAMERA)
}

/// Background-image drop: camera view and nothing under the cursor.
pub fn ima_bg_drop_poll(ctx: &DropContext, drag: &Drag) -> bool {
    ima_drop_poll(ctx, drag)
        && ctx.object_under_cursor.is_none()
        && ima_bg_is_camera_view(ctx)
}

/// Empty-image drop: empty space, or an existing image empty.
pub fn ima_empty_drop_poll(ctx: &DropContext, drag: &Drag) -> bool {
    if !ima_drop_poll(ctx, drag) { return false; }
    match ctx.object_under_cursor {
        None => true,
        Some(ob) => ob.ob_type == OB_EMPTY
            && ob.empty_drawtype == OB_EMPTY_IMAGE,
    }
}

/// Geometry-nodes drop: node tree whose type is geometry, whether a
/// local ID or an asset carrying the type in its metadata.
pub fn geometry_nodes_drop_poll(ctx: &DropContext, drag: &Drag) -> bool {
    if !drop_id_poll(ctx, drag, ID_NT) { return false; }
    match drag.kind {
        DragKind::Id | DragKind::Asset =>
            drag.node_tree_type == Some(NTREE_GEOMETRY),
        _ => true,
    }
}

pub fn object_data_drop_tooltip() -> &'static str {
    "Create object instance from object-data"
}

/// Tooltip anchor: window coords converted to region coords.
pub fn tooltip_mval(xy: [i32; 2], region_origin: [i32; 2]) -> [i32; 2] {
    [xy[0] - region_origin[0], xy[1] - region_origin[1]]
}

/// Snap-cursor preview state attached to a drop box.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DropSnapState {
    pub draw_plane: bool,
    pub draw_box: bool,
    pub box_dimensions: Vec3,
    pub color_box: [u8; 4],
}

pub fn drop_snap_init(existing: Option<DropSnapState>) -> DropSnapState {
    existing.unwrap_or(DropSnapState {
        draw_plane: true, ..Default::default() })
}

/// On enter (object/collection): start snap preview unless the asset
/// will be linked (transform not editable then). A known size adds a
/// half-extent preview box in the gizmo primary color.
pub fn ob_drop_on_enter(drag: &Drag, local_dimensions: Option<Vec3>,
                        gizmo_primary: [u8; 4]) -> Option<DropSnapState> {
    if drag.will_import_linked { return None; }
    let mut state = drop_snap_init(None);
    let dimensions = match drag.kind {
        DragKind::Id => local_dimensions.unwrap_or([0.0; 3]),
        _ => drag.asset_dimensions.unwrap_or([0.0; 3]),
    };
    if dimensions != [0.0; 3] {
        state.box_dimensions =
            [dimensions[0] * 0.5, dimensions[1] * 0.5, dimensions[2] * 0.5];
        state.color_box = gizmo_primary;
        state.draw_box = true;
    }
    Some(state)
}

pub fn mat4_identity() -> Mat4 {
    [[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]]
}

/// Final drop matrix: snap plane orientation at the snap location,
/// rescaled by the object's scale, offset so the bound-box bottom
/// center sits on the plane.
pub fn ob_drop_matrix_from_snap(plane_omat: &Mat3, snap_loc: Vec3,
                                object_scale: Vec3,
                                boundbox: Option<(Vec3, Vec3)>) -> Mat4 {
    let mut m = mat4_identity();
    for c in 0..3 {
        for r in 0..3 { m[c][r] = plane_omat[c][r] * object_scale[c]; }
    }
    m[3] = [snap_loc[0], snap_loc[1], snap_loc[2], 1.0];
    if let Some((bb_min, bb_max)) = boundbox {
        let mut offset = [(bb_min[0]+bb_max[0])*0.5,
                          (bb_min[1]+bb_max[1])*0.5, bb_min[2]];
        // Transform offset by the rotation/scale part.
        let rotated = [
            m[0][0]*offset[0] + m[1][0]*offset[1] + m[2][0]*offset[2],
            m[0][1]*offset[0] + m[1][1]*offset[1] + m[2][1]*offset[2],
            m[0][2]*offset[0] + m[1][2]*offset[1] + m[2][2]*offset[2],
        ];
        offset = rotated;
        m[3][0] -= offset[0];
        m[3][1] -= offset[1];
        m[3][2] -= offset[2];
    }
    m
}

/// What a copy handler writes into the operator properties.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DropCopy {
    pub session_uid: Option<u32>,
    pub name: Option<String>,
    pub id_type: Option<u16>,
    pub path: Option<String>,
    /// Import the asset first, then make selected objects local so
    /// they can be transformed (collections optionally localized too).
    pub import_asset: bool,
    pub make_selected_local: bool,
    pub localize_parent_collections: bool,
}

pub fn ob_drop_copy_local_id(drag: &Drag) -> DropCopy {
    DropCopy { session_uid: Some(drag.local_session_uid),
               ..Default::default() }
}
pub fn ob_drop_copy_external_asset(imported_session_uid: u32) -> DropCopy {
    DropCopy { session_uid: Some(imported_session_uid), import_asset: true,
               make_selected_local: true,
               localize_parent_collections: false, ..Default::default() }
}
pub fn collection_drop_copy_local_id(drag: &Drag) -> DropCopy {
    DropCopy { session_uid: Some(drag.local_session_uid),
               ..Default::default() }
}
pub fn collection_drop_copy_external_asset(imported_session_uid: u32)
    -> DropCopy
{
    DropCopy { session_uid: Some(imported_session_uid), import_asset: true,
               make_selected_local: true,
               localize_parent_collections: true, ..Default::default() }
}
pub fn id_drop_copy(drag: &Drag) -> DropCopy {
    DropCopy { session_uid: Some(drag.local_session_uid),
               name: Some(drag.item_name().to_string()),
               import_asset: drag.kind == DragKind::Asset,
               ..Default::default() }
}
pub fn id_drop_copy_with_type(ctx: &DropContext, drag: &Drag) -> DropCopy {
    let mut copy = id_drop_copy(drag);
    let ty = drop_id_type(ctx, drag);
    copy.id_type = if ty == 0 { None } else { Some(ty) };
    copy
}
pub fn id_path_drop_copy(drag: &Drag) -> DropCopy {
    DropCopy { session_uid: Some(drag.local_session_uid),
               name: Some(drag.item_name().to_string()),
               path: drag.path.clone(),
               import_asset: drag.kind == DragKind::Asset,
               ..Default::default() }
}
pub fn geometry_nodes_drop_copy(drag: &Drag) -> DropCopy {
    id_drop_copy(drag)
}

/// IDs to make local: selected linked objects, plus (optionally) their
/// parent collections; already-local IDs are skipped. A second remap
/// pass over the localized set is required upstream because localized
/// IDs may point at each other.
pub fn make_local_plan(selected: &[(u64, bool, Option<u64>)],
                       localize_parent_collections: bool) -> Vec<u64> {
    let mut plan: Vec<u64> = Vec::new();
    if localize_parent_collections {
        for &(_, _, parent_collection) in selected {
            if let Some(collection) = parent_collection {
                if !plan.contains(&collection) { plan.push(collection); }
            }
        }
    }
    for &(id, is_linked, _) in selected {
        if is_linked && !plan.contains(&id) { plan.push(id); }
    }
    plan
}

#[derive(Clone, Copy, Debug)]
pub struct DropBoxDesc {
    pub operator: &'static str,
    pub poll: &'static str,
    pub copy: &'static str,
    pub tooltip: Option<&'static str>,
    pub snap_preview: bool,
}

/// Registration table for the "View3D" drop-box map, in upstream order.
pub const DROPBOXES: &[DropBoxDesc] = &[
    DropBoxDesc { operator: "OBJECT_OT_add_named",
        poll: "view3d_ob_drop_poll_local_id",
        copy: "view3d_ob_drop_copy_local_id", tooltip: None,
        snap_preview: true },
    DropBoxDesc { operator: "OBJECT_OT_transform_to_mouse",
        poll: "view3d_ob_drop_poll_external_asset",
        copy: "view3d_ob_drop_copy_external_asset", tooltip: None,
        snap_preview: true },
    DropBoxDesc { operator: "OBJECT_OT_collection_external_asset_drop",
        poll: "view3d_collection_drop_poll_external_asset",
        copy: "view3d_collection_drop_copy_external_asset", tooltip: None,
        snap_preview: true },
    DropBoxDesc { operator: "OBJECT_OT_collection_instance_add",
        poll: "view3d_collection_drop_poll_local_id",
        copy: "view3d_collection_drop_copy_local_id", tooltip: None,
        snap_preview: true },
    DropBoxDesc { operator: "OBJECT_OT_drop_named_material",
        poll: "view3d_mat_drop_poll", copy: "view3d_id_drop_copy",
        tooltip: Some("view3d_mat_drop_tooltip"), snap_preview: false },
    DropBoxDesc { operator: "OBJECT_OT_drop_geometry_nodes",
        poll: "view3d_geometry_nodes_drop_poll",
        copy: "view3d_geometry_nodes_drop_copy",
        tooltip: Some("view3d_geometry_nodes_drop_tooltip"),
        snap_preview: false },
    DropBoxDesc { operator: "VIEW3D_OT_camera_background_image_add",
        poll: "view3d_ima_bg_drop_poll", copy: "view3d_id_path_drop_copy",
        tooltip: None, snap_preview: false },
    DropBoxDesc { operator: "OBJECT_OT_empty_image_add",
        poll: "view3d_ima_empty_drop_poll",
        copy: "view3d_id_path_drop_copy", tooltip: None,
        snap_preview: false },
    DropBoxDesc { operator: "OBJECT_OT_data_instance_add",
        poll: "view3d_object_data_drop_poll",
        copy: "view3d_id_drop_copy_with_type",
        tooltip: Some("view3d_object_data_drop_tooltip"),
        snap_preview: false },
    DropBoxDesc { operator: "VIEW3D_OT_drop_world",
        poll: "view3d_world_drop_poll", copy: "view3d_id_drop_copy",
        tooltip: None, snap_preview: false },
];

pub const DROPBOX_MAP_NAME: &str = "View3D";

#[cfg(test)]
mod tests {
    use super::*;
    fn drag(kind: DragKind, ty: u16) -> Drag {
        Drag { kind, local_id_type: Some(ty), local_session_uid: 42,
               local_name: "Cube".to_string(), ..Default::default() }
    }
    #[test]
    fn object_polls_split_local_and_asset() {
        let ctx = DropContext::default();
        let local = drag(DragKind::Id, ID_OB);
        assert!(ob_drop_poll_local_id(&ctx, &local));
        assert!(!ob_drop_poll_external_asset(&ctx, &local));
        let mut asset = drag(DragKind::Asset, ID_OB);
        asset.local_id_type = None;
        asset.asset_id_type = Some(ID_OB);
        assert!(ob_drop_poll_external_asset(&ctx, &asset));
        let overlap = DropContext { over_overlap_region: true,
                                    ..Default::default() };
        assert!(!ob_drop_poll(&overlap, &local));
        assert_eq!(drop_id_type(&overlap, &local), 0);
    }
    #[test]
    fn material_and_image_polls() {
        let mut ctx = DropContext::default();
        let mat = drag(DragKind::Id, ID_MA);
        assert!(!mat_drop_poll(&ctx, &mat));
        ctx.object_under_cursor = Some(CursorObject {
            ob_type: 1, empty_drawtype: 0, editable: true,
            override_library: false });
        assert!(mat_drop_poll(&ctx, &mat));
        ctx.object_under_cursor.as_mut().unwrap().override_library = true;
        assert!(!mat_drop_poll(&ctx, &mat));

        let ima = drag(DragKind::Id, ID_IM);
        let mut cam_ctx = DropContext { persp: RV3D_CAMOB,
            camera_type: Some(OB_CAMERA), ..Default::default() };
        assert!(ima_bg_drop_poll(&cam_ctx, &ima));
        cam_ctx.object_under_cursor = Some(CursorObject {
            ob_type: OB_EMPTY, empty_drawtype: OB_EMPTY_IMAGE,
            editable: true, override_library: false });
        assert!(!ima_bg_drop_poll(&cam_ctx, &ima));
        assert!(ima_empty_drop_poll(&cam_ctx, &ima));
    }
    #[test]
    fn geometry_nodes_and_data_polls() {
        let ctx = DropContext::default();
        let mut tree = drag(DragKind::Id, ID_NT);
        tree.node_tree_type = Some(NTREE_GEOMETRY);
        assert!(geometry_nodes_drop_poll(&ctx, &tree));
        tree.node_tree_type = Some(1);
        assert!(!geometry_nodes_drop_poll(&ctx, &tree));
        assert!(object_data_drop_poll(&ctx, &drag(DragKind::Id, ID_ME)));
        assert!(!object_data_drop_poll(&ctx, &drag(DragKind::Id, ID_MA)));
    }
    #[test]
    fn snap_preview_and_matrix() {
        let mut d = drag(DragKind::Asset, ID_OB);
        d.asset_dimensions = Some([2.0, 4.0, 6.0]);
        let state = ob_drop_on_enter(&d, None, [255, 0, 0, 255]).unwrap();
        assert!(state.draw_plane && state.draw_box);
        assert_eq!(state.box_dimensions, [1.0, 2.0, 3.0]);
        d.will_import_linked = true;
        assert!(ob_drop_on_enter(&d, None, [0; 4]).is_none());

        let plane = [[1.0,0.0,0.0],[0.0,1.0,0.0],[0.0,0.0,1.0]];
        let m = ob_drop_matrix_from_snap(&plane, [10.0, 0.0, 0.0],
            [1.0,1.0,1.0], Some(([-1.0,-1.0,0.0],[1.0,1.0,2.0])));
        assert_eq!(m[3], [10.0, 0.0, 0.0, 1.0]);
        let m2 = ob_drop_matrix_from_snap(&plane, [0.0; 3], [2.0,1.0,1.0],
            Some(([0.0,0.0,1.0],[2.0,2.0,3.0])));
        // Bottom-center (1,1,1) scaled x2 in X -> offset (2,1,1).
        assert_eq!(m2[3], [-2.0, -1.0, -1.0, 1.0]);
    }
    #[test]
    fn copy_descriptors_and_table() {
        let d = drag(DragKind::Id, ID_OB);
        assert_eq!(ob_drop_copy_local_id(&d).session_uid, Some(42));
        let ext = collection_drop_copy_external_asset(7);
        assert!(ext.make_selected_local && ext.localize_parent_collections);
        assert_eq!(DROPBOXES.len(), 10);
        assert_eq!(DROPBOXES[0].operator, "OBJECT_OT_add_named");
        assert_eq!(DROPBOXES[9].operator, "VIEW3D_OT_drop_world");
        let plan = make_local_plan(&[(1, true, Some(9)), (2, false, Some(9))],
                                   true);
        assert_eq!(plan, vec![9, 1]);
    }
}

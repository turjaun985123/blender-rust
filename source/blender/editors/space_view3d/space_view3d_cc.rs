//! Rust equivalent of the 3D viewport space type: creation/duplication
//! of the space and its regions, per-region view matrices, shade/render
//! preview bookkeeping, sidebar panel contexts per object mode, listener
//! redraw classification, ID remap/foreach descriptors, and the space
//! type registration table. Window-manager, gizmo, IME, message-bus and
//! blend-file machinery are represented as descriptors/effects.

pub const ORIGINAL_PATH: &str = "source/blender/editors/space_view3d/space_view3d.cc";
pub const ORIGINAL_LINES: u32 = 1821;
pub const STATUS: &str = "written-partial: WM/gizmo/IME/message-bus/blend IO as descriptors and effects; listener tables summarized by category";

pub type Vec3 = [f32; 3];
pub type Mat4 = [[f32; 4]; 4];

pub const SPACE_VIEW3D: i32 = 1;
pub const RGN_TYPE_WINDOW: i32 = 0;
pub const RGN_TYPE_HEADER: i32 = 1;
pub const RGN_TYPE_UI: i32 = 4;
pub const RGN_TYPE_TOOLS: i32 = 5;
pub const RGN_TYPE_TOOL_HEADER: i32 = 12;
pub const RGN_TYPE_ASSET_SHELF: i32 = 14;
pub const RGN_TYPE_ASSET_SHELF_HEADER: i32 = 15;
pub const RGN_TYPE_XR: i32 = 13;
pub const RV3D_ORTHO: i8 = 0;
pub const RV3D_PERSP: i8 = 1;
pub const RV3D_CAMOB: i8 = 2;
pub const RV3D_VIEW_USER: i8 = 0;
pub const RV3D_LOCK_ROTATION: u8 = 1 << 0;
pub const OB_SOLID: i32 = 3;
pub const OB_RENDER: i32 = 6;
pub const V3D_LOCAL_COLLECTIONS: i16 = 1 << 0;
pub const V3D_XR_SESSION_MIRROR: i16 = 1 << 4;

pub fn mat4_identity() -> Mat4 {
    [[1.0,0.0,0.0,0.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0],[0.0,0.0,0.0,1.0]]
}
pub fn mat4_mul(a: &Mat4, b: &Mat4) -> Mat4 {
    let mut r = [[0.0f32; 4]; 4];
    for c in 0..4 { for row in 0..4 {
        r[c][row] = (0..4).map(|k| a[k][row] * b[c][k]).sum();
    } }
    r
}
pub fn mat4_is_zero(m: &Mat4) -> bool {
    m.iter().flatten().all(|v| *v == 0.0)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Align { Top, Bottom, Left, Right, None, BottomHideWithPrev }

#[derive(Clone, Debug)]
pub struct RegionView3d {
    pub viewquat: [f32; 4],
    pub persp: i8,
    pub view: i8,
    pub dist: f32,
    pub viewlock: u8,
    pub viewmat: Mat4,
    pub persmat: Mat4,
    pub viewmatob: Mat4,
    pub persmatob: Mat4,
    pub clip_local: [[f32; 4]; 6],
    pub has_render_preview: bool,
}

impl Default for RegionView3d {
    fn default() -> Self {
        Self { viewquat: [1.0, 0.0, 0.0, 0.0], persp: RV3D_PERSP,
               view: RV3D_VIEW_USER, dist: 10.0, viewlock: 0,
               viewmat: mat4_identity(), persmat: mat4_identity(),
               viewmatob: mat4_identity(), persmatob: mat4_identity(),
               clip_local: [[0.0; 4]; 6], has_render_preview: false }
    }
}

#[derive(Clone, Debug)]
pub struct Region {
    pub regiontype: i32,
    pub alignment: Align,
    pub hidden: bool,
    pub hidden_by_user: bool,
    pub rv3d: Option<RegionView3d>,
    pub redraw_tagged: bool,
}

impl Region {
    fn new(regiontype: i32, alignment: Align, hidden: bool) -> Self {
        Self { regiontype, alignment, hidden, hidden_by_user: false,
               rv3d: None, redraw_tagged: false }
    }
}

#[derive(Clone, Debug)]
pub struct View3d {
    pub camera: Option<u64>,
    pub regions: Vec<Region>,
    pub flag: i16,
    pub shading_type: i32,
    pub has_local_view: bool,
    pub local_collections_uid: u32,
    pub has_shading_props: bool,
    pub viewer_path: Vec<u64>,
    pub object_centers: Vec<u64>,
}

impl Default for View3d {
    fn default() -> Self {
        Self { camera: None, regions: Vec::new(), flag: 0,
               shading_type: OB_SOLID, has_local_view: false,
               local_collections_uid: 0, has_shading_props: false,
               viewer_path: Vec::new(), object_centers: Vec::new() }
    }
}

/// Create a fresh space: scene camera adopted, seven regions in
/// upstream order, tool header/assets/tools/sidebar hidden initially,
/// main region with a default perspective region-view (dist 10).
pub fn view3d_create(scene_camera: Option<u64>, header_bottom: bool) -> View3d {
    let header_align = if header_bottom { Align::Bottom } else { Align::Top };
    let mut regions = vec![
        Region::new(RGN_TYPE_HEADER, header_align, false),
        Region::new(RGN_TYPE_TOOL_HEADER, header_align, true),
        Region::new(RGN_TYPE_ASSET_SHELF, Align::Bottom, true),
        Region::new(RGN_TYPE_ASSET_SHELF_HEADER, Align::BottomHideWithPrev, false),
        Region::new(RGN_TYPE_TOOLS, Align::Left, true),
        Region::new(RGN_TYPE_UI, Align::Right, true),
        Region::new(RGN_TYPE_WINDOW, Align::None, false),
    ];
    regions[1].hidden_by_user = true;
    regions[6].rv3d = Some(RegionView3d::default());
    View3d { camera: scene_camera, regions, ..View3d::default() }
}

/// Duplicate: runtime/local-view state dropped, local-collections and
/// XR-mirror flags cleared, rendered shading downgraded to solid so a
/// copy never starts a render preview on its own.
pub fn view3d_duplicate(src: &View3d) -> View3d {
    let mut dst = src.clone();
    dst.has_local_view = false;
    dst.local_collections_uid = 0;
    dst.flag &= !(V3D_LOCAL_COLLECTIONS | V3D_XR_SESSION_MIRROR);
    if dst.shading_type == OB_RENDER { dst.shading_type = OB_SOLID; }
    dst
}

/// Free/exit bookkeeping: returns what the caller must release.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FreeReport {
    pub local_view: bool,
    pub local_stats: bool,
    pub properties_storage: bool,
    pub shading_props: bool,
    pub viewer_path_cleared: bool,
}

pub fn view3d_free(v3d: &mut View3d) -> FreeReport {
    let report = FreeReport {
        local_view: v3d.has_local_view, local_stats: true,
        properties_storage: true, shading_props: v3d.has_shading_props,
        viewer_path_cleared: !v3d.viewer_path.is_empty(),
    };
    v3d.has_local_view = false;
    v3d.has_shading_props = false;
    v3d.viewer_path.clear();
    report
}

/// First unlocked window region, preferring perspective/camera views.
pub fn ed_view3d_area_user_region(regions: &[Region]) -> Option<usize> {
    let mut first_unlocked = None;
    for (i, region) in regions.iter().enumerate() {
        if region.regiontype != RGN_TYPE_WINDOW { continue; }
        let Some(rv3d) = &region.rv3d else { continue };
        if rv3d.viewlock & RV3D_LOCK_ROTATION != 0 { continue; }
        if first_unlocked.is_none() { first_unlocked = Some(i); }
        if rv3d.persp == RV3D_PERSP || rv3d.persp == RV3D_CAMOB {
            return Some(i);
        }
    }
    first_unlocked
}

/// Object-space view/perspective matrices plus local clipping planes
/// (world clip planes transformed by the inverse-transpose role is
/// approximated by transforming plane normals with the object matrix
/// and re-deriving offsets; exact for rigid transforms).
pub fn ed_view3d_init_mats_rv3d(rv3d: &mut RegionView3d,
                                object_to_world: &Mat4,
                                clip: &[[f32; 4]; 6]) {
    rv3d.viewmatob = mat4_mul(&rv3d.viewmat, object_to_world);
    rv3d.persmatob = mat4_mul(&rv3d.persmat, object_to_world);
    for (dst, plane) in rv3d.clip_local.iter_mut().zip(clip.iter()) {
        // Plane in object space: n' = M^T n, d' = d + n . t.
        let n = [plane[0], plane[1], plane[2]];
        let mut out = [0.0f32; 4];
        for i in 0..3 {
            out[i] = object_to_world[i][0]*n[0]
                   + object_to_world[i][1]*n[1]
                   + object_to_world[i][2]*n[2];
        }
        out[3] = plane[3] + n[0]*object_to_world[3][0]
               + n[1]*object_to_world[3][1] + n[2]*object_to_world[3][2];
        *dst = out;
    }
}

/// GL variant additionally multiplies the current GPU matrix; reported
/// as the matrix the caller must multiply in.
pub fn ed_view3d_init_mats_rv3d_gl(rv3d: &mut RegionView3d,
                                   object_to_world: &Mat4,
                                   clip: &[[f32; 4]; 6]) -> Mat4 {
    ed_view3d_init_mats_rv3d(rv3d, object_to_world, clip);
    *object_to_world
}

pub fn ed_view3d_clear_mats_rv3d(rv3d: &mut RegionView3d) {
    rv3d.viewmatob = [[0.0; 4]; 4];
    rv3d.persmatob = [[0.0; 4]; 4];
}

pub fn ed_view3d_check_mats_rv3d(rv3d: &RegionView3d) -> bool {
    mat4_is_zero(&rv3d.viewmatob) && mat4_is_zero(&rv3d.persmatob)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Effect {
    KillRenderPreviewJobs,
    FreeExternalEngine,
    FreeDrawRegion(usize),
    TagRedraw(usize),
}

/// Stopping a render preview kills preview jobs, frees the external
/// engine, and always frees the region draw data for a full reset.
pub fn ed_view3d_stop_render_preview(region_index: usize,
                                     region: &mut Region) -> Vec<Effect> {
    let mut effects = Vec::new();
    if let Some(rv3d) = &mut region.rv3d {
        if rv3d.has_render_preview {
            effects.push(Effect::KillRenderPreviewJobs);
            effects.push(Effect::FreeExternalEngine);
            rv3d.has_render_preview = false;
        }
    }
    effects.push(Effect::FreeDrawRegion(region_index));
    effects
}

/// Leaving rendered shading stops previews in every window region.
pub fn ed_view3d_shade_update(v3d: &mut View3d) -> Vec<Effect> {
    let mut effects = Vec::new();
    if v3d.shading_type != OB_RENDER {
        for i in 0..v3d.regions.len() {
            if v3d.regions[i].regiontype == RGN_TYPE_WINDOW
                && v3d.regions[i].rv3d.is_some() {
                let mut region = std::mem::replace(
                    &mut v3d.regions[i],
                    Region::new(RGN_TYPE_WINDOW, Align::None, false));
                effects.extend(ed_view3d_stop_render_preview(i, &mut region));
                v3d.regions[i] = region;
            }
        }
    }
    effects
}

/// Object modes as the context reports them (subset naming is exact;
/// values are local discriminants, strings are the contract).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContextMode {
    Object, EditMesh, EditCurve, EditCurves, EditSurface, EditText,
    EditArmature, EditMetaball, EditLattice, EditGreasePencil,
    PaintGreasePencil, SculptGreasePencil, WeightGreasePencil,
    VertexGreasePencil, EditPointCloud, Pose, Sculpt, PaintWeight,
    PaintVertex, PaintTexture, Particle, SculptCurves,
    PaintGpencilLegacy, SculptGpencilLegacy, WeightGpencilLegacy,
    VertexGpencilLegacy, EditGpencilLegacy, Other,
}

impl ContextMode {
    pub fn mode_string(&self) -> &'static str {
        match self {
            Self::Object => "objectmode",
            Self::EditMesh => "editmesh",
            Self::Pose => "posemode",
            _ => "objectmode",
        }
    }
    fn suffixes(&self) -> &'static [&'static str] {
        match self {
            Self::EditMesh => &[".mesh_edit"],
            Self::EditCurve | Self::EditSurface => &[".curve_edit"],
            Self::EditCurves => &[".curves_edit"],
            Self::EditText => &[".text_edit"],
            Self::EditArmature => &[".armature_edit"],
            Self::EditMetaball => &[".mball_edit"],
            Self::EditLattice => &[".lattice_edit"],
            Self::EditGreasePencil => &[".grease_pencil_edit"],
            Self::PaintGreasePencil => &[".grease_pencil_paint"],
            Self::SculptGreasePencil => &[".grease_pencil_sculpt"],
            Self::WeightGreasePencil => &[".greasepencil_weight"],
            Self::VertexGreasePencil => &[".greasepencil_vertex"],
            Self::EditPointCloud => &[".pointcloud_edit"],
            Self::Pose => &[".posemode"],
            Self::Sculpt => &[".paint_common", ".sculpt_mode"],
            Self::PaintWeight => &[".paint_common", ".weightpaint"],
            Self::PaintVertex => &[".paint_common", ".vertexpaint"],
            Self::PaintTexture => &[".paint_common", ".imagepaint"],
            Self::Particle => &[".paint_common", ".particlemode"],
            Self::Object => &[".objectmode"],
            Self::PaintGpencilLegacy => &[".greasepencil_paint"],
            Self::SculptGpencilLegacy => &[".greasepencil_sculpt"],
            Self::WeightGpencilLegacy => &[".greasepencil_weight"],
            Self::VertexGpencilLegacy => &[".greasepencil_vertex"],
            Self::EditGpencilLegacy => &[".greasepencil_edit"],
            Self::SculptCurves => &[".paint_common", ".curves_sculpt"],
            Self::Other => &[],
        }
    }
}

/// Sidebar panel contexts: mode string first, then up to two dotted
/// suffix contexts (legacy grease-pencil modes get their suffix in the
/// second pass upstream; net result is the same single suffix).
pub fn ed_view3d_buttons_contexts(mode: ContextMode,
                                 mode_string: &'static str)
    -> [Option<&'static str>; 4]
{
    let mut out = [None; 4];
    out[0] = Some(mode_string);
    for (i, suffix) in mode.suffixes().iter().take(2).enumerate() {
        out[1 + i] = Some(suffix);
    }
    out
}

/// Notifier categories relevant to region listeners.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotifierCategory {
    Animation, Object, Scene, Space, Gpencil, Geometry, Other,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Redraw {
    None, Region, Header, Buttons, All,
}

/// Summarized listener routing: animation/object/scene changes redraw
/// the main region; space changes redraw everything; geometry data
/// changes redraw main + sidebar.
pub fn listener_redraw(category: NotifierCategory) -> Redraw {
    match category {
        NotifierCategory::Animation | NotifierCategory::Object
        | NotifierCategory::Scene | NotifierCategory::Gpencil => Redraw::Region,
        NotifierCategory::Space => Redraw::All,
        NotifierCategory::Geometry => Redraw::Buttons,
        NotifierCategory::Other => Redraw::None,
    }
}

/// Cursor choice for the main region by tool/mode summary.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cursor { Default, Crosshair, Paint, Eyedropper, Knife }

pub fn main_region_cursor(tool_is_annotate: bool, paint_mode: bool,
                          picking: bool) -> Cursor {
    if picking { Cursor::Eyedropper }
    else if paint_mode { Cursor::Paint }
    else if tool_is_annotate { Cursor::Crosshair }
    else { Cursor::Default }
}

/// ID remapping: camera, viewer path and object centers follow the
/// mapping; unmapped IDs are dropped from lists, camera cleared.
pub fn view3d_id_remap(v3d: &mut View3d, map: &dyn Fn(u64) -> Option<u64>) {
    v3d.camera = v3d.camera.and_then(map);
    v3d.viewer_path = v3d.viewer_path.iter().filter_map(|id| map(*id)).collect();
    v3d.object_centers =
        v3d.object_centers.iter().filter_map(|id| map(*id)).collect();
}

pub fn view3d_foreach_id(v3d: &View3d) -> Vec<u64> {
    let mut ids = Vec::new();
    if let Some(cam) = v3d.camera { ids.push(cam); }
    ids.extend(&v3d.viewer_path);
    ids.extend(&v3d.object_centers);
    ids
}

/// Region-type registration descriptor (callbacks named, not bound).
#[derive(Clone, Copy, Debug)]
pub struct RegionTypeDesc {
    pub regionid: i32,
    pub keymap_flags: &'static str,
    pub draw: &'static str,
    pub init: &'static str,
    pub listener: &'static str,
}

pub const REGION_TYPES: &[RegionTypeDesc] = &[
    RegionTypeDesc { regionid: RGN_TYPE_WINDOW,
        keymap_flags: "gizmo|tool|gpencil",
        draw: "view3d_main_region_draw", init: "view3d_main_region_init",
        listener: "view3d_main_region_listener" },
    RegionTypeDesc { regionid: RGN_TYPE_UI,
        keymap_flags: "ui|frames", draw: "ED_region_panels_draw",
        init: "view3d_buttons_region_init",
        listener: "view3d_buttons_region_listener" },
    RegionTypeDesc { regionid: RGN_TYPE_TOOLS,
        keymap_flags: "ui|frames", draw: "view3d_tools_region_draw",
        init: "view3d_tools_region_init",
        listener: "view3d_buttons_region_listener" },
    RegionTypeDesc { regionid: RGN_TYPE_TOOL_HEADER,
        keymap_flags: "ui|view2d|frames|header",
        draw: "view3d_tools_header_region_draw",
        init: "view3d_header_region_init",
        listener: "view3d_header_region_listener" },
    RegionTypeDesc { regionid: RGN_TYPE_HEADER,
        keymap_flags: "ui|view2d|frames|header",
        draw: "view3d_header_region_draw",
        init: "view3d_header_region_init",
        listener: "view3d_header_region_listener" },
    RegionTypeDesc { regionid: RGN_TYPE_ASSET_SHELF,
        keymap_flags: "ui|asset_shelf|frames",
        draw: "asset_shelf_region_draw",
        init: "view3d_asset_shelf_region_init",
        listener: "asset_shelf_region_listen" },
    RegionTypeDesc { regionid: RGN_TYPE_ASSET_SHELF_HEADER,
        keymap_flags: "ui|asset_shelf|view2d|footer",
        draw: "asset_shelf_header_region",
        init: "asset_shelf_header_region_init",
        listener: "asset_shelf_header_region_listen" },
    RegionTypeDesc { regionid: RGN_TYPE_XR,
        keymap_flags: "", draw: "", init: "", listener: "" },
];

#[derive(Clone, Copy, Debug)]
pub struct SpaceTypeDesc {
    pub spaceid: i32,
    pub name: &'static str,
    pub create: &'static str,
    pub free: &'static str,
    pub duplicate: &'static str,
    pub operatortypes: &'static str,
    pub keymap: &'static str,
    pub dropboxes: &'static str,
    pub gizmos: &'static str,
    pub context: &'static str,
}

pub const SPACE_TYPE: SpaceTypeDesc = SpaceTypeDesc {
    spaceid: SPACE_VIEW3D, name: "View3D",
    create: "view3d_create", free: "view3d_free",
    duplicate: "view3d_duplicate", operatortypes: "view3d_operatortypes",
    keymap: "view3d_keymap", dropboxes: "view3d_dropboxes",
    gizmos: "view3d_widgets", context: "view3d_context",
};

/// Blend write/read field summary for the space (order is descriptive).
pub const BLEND_FIELDS: &[&str] = &[
    "camera", "regions", "flag", "shading", "overlay", "grid",
    "clip_start", "clip_end", "lens", "viewer_path",
];

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn create_defaults() {
        let v3d = view3d_create(Some(9), false);
        assert_eq!(v3d.camera, Some(9));
        assert_eq!(v3d.regions.len(), 7);
        let main = &v3d.regions[6];
        assert_eq!(main.regiontype, RGN_TYPE_WINDOW);
        let rv3d = main.rv3d.as_ref().unwrap();
        assert_eq!(rv3d.dist, 10.0);
        assert_eq!(rv3d.persp, RV3D_PERSP);
        assert!(v3d.regions[5].hidden); // sidebar starts hidden
    }
    #[test]
    fn duplicate_sanitizes() {
        let mut v3d = view3d_create(None, true);
        v3d.shading_type = OB_RENDER;
        v3d.has_local_view = true;
        v3d.flag = V3D_LOCAL_COLLECTIONS | V3D_XR_SESSION_MIRROR;
        let dup = view3d_duplicate(&v3d);
        assert_eq!(dup.shading_type, OB_SOLID);
        assert!(!dup.has_local_view);
        assert_eq!(dup.flag, 0);
    }
    #[test]
    fn shade_update_stops_preview() {
        let mut v3d = view3d_create(None, false);
        v3d.regions[6].rv3d.as_mut().unwrap().has_render_preview = true;
        v3d.shading_type = OB_RENDER;
        assert!(ed_view3d_shade_update(&mut v3d).is_empty());
        v3d.shading_type = OB_SOLID;
        let fx = ed_view3d_shade_update(&mut v3d);
        assert!(fx.contains(&Effect::KillRenderPreviewJobs));
        assert!(!v3d.regions[6].rv3d.as_ref().unwrap().has_render_preview);
    }
    #[test]
    fn contexts_and_mats() {
        let ctx = ed_view3d_buttons_contexts(ContextMode::Sculpt, "sculpt_mode");
        assert_eq!(ctx[1], Some(".paint_common"));
        assert_eq!(ctx[2], Some(".sculpt_mode"));
        let mut rv3d = RegionView3d::default();
        let mut ob = mat4_identity(); ob[3][0] = 2.0;
        ed_view3d_init_mats_rv3d(&mut rv3d, &ob, &[[0.0;4];6]);
        assert_eq!(rv3d.viewmatob[3][0], 2.0);
        ed_view3d_clear_mats_rv3d(&mut rv3d);
        assert!(ed_view3d_check_mats_rv3d(&rv3d));
    }
    #[test]
    fn remap_drops_unmapped() {
        let mut v3d = view3d_create(Some(1), false);
        v3d.viewer_path = vec![1, 2];
        view3d_id_remap(&mut v3d, &|id| if id == 1 { Some(10) } else { None });
        assert_eq!(v3d.camera, Some(10));
        assert_eq!(v3d.viewer_path, vec![10]);
    }
}

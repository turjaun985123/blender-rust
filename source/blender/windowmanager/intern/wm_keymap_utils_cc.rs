//! Rust equivalent of upstream `wm_keymap_utils.cc`: keymap-item wrappers
//! for menus/panels/tools, context/operator keymap guessing tables, and
//! event-modifier use queries, over stand-in records.

pub const ORIGINAL_PATH: &str = "source/blender/windowmanager/intern/wm_keymap_utils.cc";
pub const ORIGINAL_LINES: u32 = 597;
pub const STATUS: &str = "written";

pub const KM_SHIFT: i32 = 1 << 0;
pub const KM_CTRL: i32 = 1 << 1;
pub const KM_ALT: i32 = 1 << 2;
pub const KM_OSKEY: i32 = 1 << 3;
pub const KM_HYPER: i32 = 1 << 4;
pub const KM_ANY: i8 = -1;
pub const KM_NOTHING: i8 = 0;
pub const KMI_INACTIVE: u8 = 1 << 0;

pub const SPACE_EMPTY: i16 = 0;
pub const SPACE_GRAPH: i16 = 2;
pub const SPACE_PROPERTIES: i16 = 4;
pub const SPACE_IMAGE: i16 = 6;
pub const SPACE_SEQ: i16 = 8;
pub const SPACE_TEXT: i16 = 9;
pub const SPACE_ACTION: i16 = 12;
pub const SPACE_NLA: i16 = 13;
pub const SPACE_NODE: i16 = 16;
pub const SPACE_CONSOLE: i16 = 18;
pub const SPACE_VIEW3D: i16 = 1;
pub const RGN_TYPE_WINDOW: i16 = 0;
pub const RGN_TYPE_UI: i16 = 4;
pub const BCONTEXT_TOOL: i16 = 14;

pub mod ctx_mode {
    pub const EDIT_MESH: i32 = 0;
    pub const EDIT_CURVE: i32 = 1;
    pub const EDIT_SURFACE: i32 = 2;
    pub const EDIT_TEXT: i32 = 3;
    pub const EDIT_ARMATURE: i32 = 4;
    pub const EDIT_METABALL: i32 = 5;
    pub const EDIT_LATTICE: i32 = 6;
    pub const EDIT_CURVES: i32 = 7;
    pub const EDIT_GREASE_PENCIL: i32 = 8;
    pub const EDIT_POINTCLOUD: i32 = 9;
    pub const POSE: i32 = 10;
    pub const SCULPT: i32 = 11;
    pub const PAINT_WEIGHT: i32 = 12;
    pub const PAINT_VERTEX: i32 = 13;
    pub const PAINT_TEXTURE: i32 = 14;
    pub const PARTICLE: i32 = 15;
    pub const OBJECT: i32 = 16;
    pub const PAINT_GPENCIL_LEGACY: i32 = 17;
    pub const EDIT_GPENCIL_LEGACY: i32 = 18;
    pub const SCULPT_GPENCIL_LEGACY: i32 = 19;
    pub const WEIGHT_GPENCIL_LEGACY: i32 = 20;
    pub const VERTEX_GPENCIL_LEGACY: i32 = 21;
    pub const SCULPT_CURVES: i32 = 22;
    pub const PAINT_GREASE_PENCIL: i32 = 23;
    pub const SCULPT_GREASE_PENCIL: i32 = 24;
    pub const WEIGHT_GREASE_PENCIL: i32 = 25;
    pub const VERTEX_GREASE_PENCIL: i32 = 26;
}
pub const SI_MODE_VIEW: i32 = 0;
pub const SI_MODE_PAINT: i32 = 1;
pub const SI_MODE_MASK: i32 = 2;
pub const SI_MODE_UV: i32 = 3;
pub const SEQ_VIEW_SEQUENCE: i32 = 1;
pub const SEQ_VIEW_PREVIEW: i32 = 2;
pub const SEQ_VIEW_SEQUENCE_PREVIEW: i32 = 3;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct KeyMapItem {
    pub idname: String,
    pub name_prop: Option<String>,
    pub keep_open: Option<bool>,
    pub type_: i16,
    pub val: i16,
    pub modifier: i32,
    pub shift: i8,
    pub ctrl: i8,
    pub alt: i8,
    pub oskey: i8,
    pub hyper: i8,
    pub flag: u8,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KeyMapItemParams {
    pub type_: i16,
    pub value: i16,
    pub modifier: i32,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct KeyMap {
    pub idname: String,
    pub spaceid: i16,
    pub regionid: i16,
    pub items: Vec<KeyMapItem>,
    pub poll_result: Option<bool>,
}

fn add_item(keymap: &mut KeyMap, op: &str, idname: &str, params: &KeyMapItemParams) -> usize {
    keymap.items.push(KeyMapItem {
        idname: op.into(),
        name_prop: Some(idname.into()),
        type_: params.type_,
        val: params.value,
        modifier: params.modifier,
        ..Default::default()
    });
    keymap.items.len() - 1
}
pub fn add_menu(keymap: &mut KeyMap, idname: &str, params: &KeyMapItemParams) -> usize {
    add_item(keymap, "WM_OT_call_menu", idname, params)
}
pub fn add_menu_pie(keymap: &mut KeyMap, idname: &str, params: &KeyMapItemParams) -> usize {
    add_item(keymap, "WM_OT_call_menu_pie", idname, params)
}
pub fn add_panel(keymap: &mut KeyMap, idname: &str, params: &KeyMapItemParams) -> usize {
    let i = add_item(keymap, "WM_OT_call_panel", idname, params);
    keymap.items[i].keep_open = Some(false);
    i
}
pub fn add_tool(keymap: &mut KeyMap, idname: &str, params: &KeyMapItemParams) -> usize {
    add_item(keymap, "WM_OT_tool_set_by_id", idname, params)
}

/// Context stand-in for guessing.
#[derive(Clone, Debug, Default)]
pub struct GuessContext {
    pub spacetype: i16,
    /// Properties editor main context (`mainb`).
    pub properties_mainb: i16,
    pub mode: i32,
    pub image_mode: i32,
    pub seq_view: i32,
    pub region_type: Option<i16>,
    /// All user keymaps to search (`WM_keymap_find_all`).
    pub keymaps: Vec<KeyMap>,
}
impl GuessContext {
    pub fn find_all(&self, idname: &str, spaceid: i16, regionid: i16) -> Option<&KeyMap> {
        self.keymaps
            .iter()
            .find(|km| km.idname == idname && km.spaceid == spaceid && km.regionid == regionid)
    }
    fn poll(&self, km: &KeyMap) -> bool {
        km.poll_result.unwrap_or(true)
    }
}

fn mode_keymap_id(mode: i32) -> Option<&'static str> {
    use ctx_mode::*;
    Some(match mode {
        EDIT_MESH => "Mesh",
        EDIT_CURVE | EDIT_SURFACE => "Curve",
        EDIT_CURVES => "Curves",
        EDIT_TEXT => "Font",
        EDIT_ARMATURE => "Armature",
        EDIT_METABALL => "Metaball",
        EDIT_LATTICE => "Lattice",
        EDIT_GREASE_PENCIL => "Grease Pencil Edit Mode",
        EDIT_POINTCLOUD => "Point Cloud",
        POSE => "Pose",
        SCULPT => "Sculpt",
        PAINT_WEIGHT => "Weight Paint",
        PAINT_VERTEX => "Vertex Paint",
        PAINT_TEXTURE => "Image Paint",
        PARTICLE => "Particle",
        OBJECT => "Object Mode",
        PAINT_GPENCIL_LEGACY => "Grease Pencil Stroke Paint Mode",
        EDIT_GPENCIL_LEGACY => "Grease Pencil Stroke Edit Mode",
        SCULPT_GPENCIL_LEGACY => "Grease Pencil Stroke Sculpt Mode",
        WEIGHT_GPENCIL_LEGACY => "Grease Pencil Stroke Weight Mode",
        VERTEX_GPENCIL_LEGACY => "Grease Pencil Stroke Vertex Mode",
        SCULPT_CURVES => "Sculpt Curves",
        PAINT_GREASE_PENCIL => "Grease Pencil Draw Mode",
        SCULPT_GREASE_PENCIL => "Grease Pencil Sculpt Mode",
        WEIGHT_GREASE_PENCIL => "Grease Pencil Weight Mode",
        VERTEX_GREASE_PENCIL => "Grease Pencil Vertex Mode",
        _ => return None,
    })
}

pub fn guess_from_context(ctx: &GuessContext) -> Option<&KeyMap> {
    let mut space_type = SPACE_EMPTY;
    let allow_properties =
        ctx.spacetype == SPACE_PROPERTIES && ctx.properties_mainb == BCONTEXT_TOOL;
    let km_id: Option<&str> = if ctx.spacetype == SPACE_VIEW3D || allow_properties {
        mode_keymap_id(ctx.mode)
    } else if ctx.spacetype == SPACE_IMAGE {
        match ctx.image_mode {
            SI_MODE_VIEW => Some("Image"),
            SI_MODE_PAINT => Some("Image Paint"),
            SI_MODE_MASK => Some("Mask Editing"),
            SI_MODE_UV => Some("UV Editor"),
            _ => None,
        }
    } else if ctx.spacetype == SPACE_SEQ {
        space_type = SPACE_SEQ;
        match ctx.seq_view {
            SEQ_VIEW_SEQUENCE => Some("Sequencer"),
            SEQ_VIEW_PREVIEW => Some("Preview"),
            SEQ_VIEW_SEQUENCE_PREVIEW => Some("Video Sequence Editor"),
            _ => None,
        }
    } else {
        return None;
    };
    let km = ctx.find_all(km_id?, space_type, RGN_TYPE_WINDOW);
    debug_assert!(km.is_some());
    km
}

pub fn guess_opname<'a>(ctx: &'a GuessContext, opname: &str) -> Option<&'a KeyMap> {
    let find = |id: &str| ctx.find_all(id, SPACE_EMPTY, RGN_TYPE_WINDOW);
    let find_space = |id: &str| ctx.find_all(id, ctx.spacetype, RGN_TYPE_WINDOW);
    let prefix = |p: &str| opname.starts_with(p);
    // Skipped upstream: BOID_OT, BUTTONS_OT, CONSTRAINT_OT, ED_OT (except
    // undo), FLUID_OT, TEXTURE_OT, WORLD_OT.
    if prefix("WM_OT") || prefix("ED_OT_undo") {
        if opname == "WM_OT_tool_set_by_id" || opname == "WM_OT_call_asset_shelf_popover" {
            if let Some(km) = guess_from_context(ctx) {
                return Some(km);
            }
        }
        return find("Window");
    }
    if prefix("SCREEN_OT") || prefix("RENDER_OT") || prefix("SOUND_OT") || prefix("SCENE_OT") {
        return find("Screen");
    }
    if prefix("GPENCIL_OT") || prefix("GREASE_PENCIL_OT") {
        return find("Grease Pencil");
    }
    if prefix("MARKER_OT") {
        return find("Markers");
    }
    if prefix("IMPORT_") || prefix("EXPORT_") {
        return find("Window");
    }
    if prefix("VIEW3D_OT") {
        return find_space("3D View");
    }
    if prefix("OBJECT_OT") {
        if prefix("OBJECT_OT_mode_set") || prefix("OBJECT_OT_transfer_mode") {
            return find("Object Non-modal");
        }
        if let Some(km) = guess_from_context(ctx) {
            return Some(km);
        }
        return find("Object Mode");
    }
    if prefix("GROUP_OT") || prefix("MATERIAL_OT") || prefix("PTCACHE_OT") || prefix("RIGIDBODY_OT")
    {
        return find("Object Mode");
    }
    // Editing modes with object-mode fallback when poll fails.
    for (p, km_id) in [
        ("MESH_OT", "Mesh"),
        ("CURVE_OT", "Curve"),
        ("SURFACE_OT", "Curve"),
        ("MBALL_OT", "Metaball"),
    ] {
        if prefix(p) {
            let km = find(km_id);
            if let Some(km) = km {
                if !ctx.poll(km) {
                    return find("Object Mode");
                }
            }
            return km;
        }
    }
    if prefix("ARMATURE_OT") || prefix("SKETCH_OT") {
        return find("Armature");
    }
    if prefix("POSE_OT") || prefix("POSELIB_OT") {
        return find(if ctx.mode == ctx_mode::OBJECT { "Object Mode" } else { "Pose" });
    }
    if prefix("SCULPT_OT") {
        return if ctx.mode == ctx_mode::SCULPT { find("Sculpt") } else { None };
    }
    if prefix("CURVES_OT") {
        return find("Curves");
    }
    if prefix("SCULPT_CURVES_OT") {
        return find("Sculpt Curves");
    }
    if prefix("LATTICE_OT") {
        return find("Lattice");
    }
    if prefix("PARTICLE_OT") {
        return find("Particle");
    }
    if prefix("POINTCLOUD_OT") {
        return find("Point Cloud");
    }
    if prefix("FONT_OT") {
        return find("Font");
    }
    if prefix("PAINT_OT_face_select") {
        return find("Paint Face Mask (Weight, Vertex, Texture)");
    }
    if prefix("PAINT_OT") || prefix("BRUSH_OT") {
        return guess_from_context(ctx);
    }
    if prefix("VIEW2D_OT") {
        return find("View2D");
    }
    if prefix("IMAGE_OT") {
        return find_space("Image");
    }
    if prefix("CLIP_OT") {
        return find_space("Clip");
    }
    if prefix("MASK_OT") {
        return find("Mask Editing");
    }
    if prefix("UV_OT") {
        if ctx.spacetype == SPACE_VIEW3D {
            if let Some(km) = find("Mesh") {
                if ctx.poll(km) {
                    return Some(km);
                }
            }
        }
        return find("UV Editor");
    }
    if prefix("NODE_OT") {
        return find_space("Node Editor");
    }
    if prefix("ANIM_OT_channels") {
        return find("Animation Channels");
    }
    if prefix("ANIM_OT") {
        let mut km = None;
        if ctx.spacetype == SPACE_VIEW3D {
            km = match ctx.mode {
                ctx_mode::OBJECT => find("Object Mode"),
                ctx_mode::POSE => find("Pose"),
                _ => None,
            };
            if ctx.region_type == Some(RGN_TYPE_UI) {
                km = find("User Interface");
            }
            if let Some(found) = km {
                if !ctx.poll(found) {
                    km = None;
                }
            }
        } else if ctx.spacetype == SPACE_PROPERTIES {
            km = find("User Interface");
        }
        return km.or_else(|| find("Animation"));
    }
    if prefix("GRAPH_OT") {
        return find_space("Graph Editor");
    }
    if prefix("ACTION_OT") {
        return find_space("Dopesheet");
    }
    if prefix("NLA_OT") {
        return find_space("NLA Editor");
    }
    if prefix("SCRIPT_OT") {
        return find_space("Script");
    }
    if prefix("TEXT_OT") {
        return find_space("Text");
    }
    if prefix("SEQUENCER_OT") {
        return find_space("Sequencer");
    }
    if prefix("CONSOLE_OT") {
        return find_space("Console");
    }
    if prefix("INFO_OT") {
        return find_space("Info");
    }
    if prefix("FILE_OT") {
        return find_space("File Browser");
    }
    if prefix("LOGIC_OT") {
        return find_space("Logic Editor");
    }
    if prefix("OUTLINER_OT") {
        return find_space("Outliner");
    }
    if prefix("TRANSFORM_OT") {
        return match ctx.spacetype {
            SPACE_VIEW3D => find_space("3D View"),
            SPACE_GRAPH => find_space("Graph Editor"),
            SPACE_ACTION => find_space("Dopesheet"),
            SPACE_NLA => find_space("NLA Editor"),
            SPACE_IMAGE => find("UV Editor"),
            SPACE_NODE => find_space("Node Editor"),
            SPACE_SEQ => find_space("Sequencer"),
            _ => None,
        };
    }
    if prefix("UI_OT") {
        return find("User Interface");
    }
    if prefix("GEOMETRY_OT") {
        if ctx.spacetype == SPACE_VIEW3D {
            return match ctx.mode {
                ctx_mode::EDIT_MESH => find("Mesh"),
                ctx_mode::EDIT_CURVES => find("Curves"),
                ctx_mode::EDIT_POINTCLOUD => find("Point Cloud"),
                ctx_mode::SCULPT => find("Sculpt"),
                ctx_mode::SCULPT_CURVES => find("Sculpt Curves"),
                _ => None,
            };
        }
        return None;
    }
    None
}

fn item_uses_modifier(kmi: &KeyMapItem, event_modifier: i32) -> bool {
    for (state, bit) in [
        (kmi.ctrl, KM_CTRL),
        (kmi.alt, KM_ALT),
        (kmi.shift, KM_SHIFT),
        (kmi.oskey, KM_OSKEY),
        (kmi.hyper, KM_HYPER),
    ] {
        if state != KM_ANY && (state == KM_NOTHING) != (event_modifier & bit == 0) {
            return false;
        }
    }
    true
}
pub fn uses_event_modifier(keymap: &KeyMap, event_modifier: i32) -> bool {
    keymap
        .items
        .iter()
        .any(|kmi| kmi.flag & KMI_INACTIVE == 0 && item_uses_modifier(kmi, event_modifier))
}

/// Link-time anchor upstream; intentionally empty.
pub fn fix_linking() {}

#[cfg(test)]
mod tests {
    use super::*;
    fn km(id: &str, space: i16) -> KeyMap {
        KeyMap { idname: id.into(), spaceid: space, regionid: RGN_TYPE_WINDOW, ..Default::default() }
    }
    fn ctx() -> GuessContext {
        GuessContext {
            spacetype: SPACE_VIEW3D,
            mode: ctx_mode::EDIT_MESH,
            keymaps: vec![
                km("Mesh", SPACE_EMPTY),
                km("Window", SPACE_EMPTY),
                km("Object Mode", SPACE_EMPTY),
                km("3D View", SPACE_VIEW3D),
                km("UV Editor", SPACE_EMPTY),
            ],
            ..Default::default()
        }
    }
    #[test]
    fn wrappers() {
        let mut k = km("Window", SPACE_EMPTY);
        let p = KeyMapItemParams { type_: 1, value: 1, modifier: 0 };
        add_menu(&mut k, "VIEW3D_MT_x", &p);
        add_panel(&mut k, "VIEW3D_PT_x", &p);
        assert_eq!(k.items[0].idname, "WM_OT_call_menu");
        assert_eq!(k.items[1].keep_open, Some(false));
    }
    #[test]
    fn guessing() {
        let c = ctx();
        assert_eq!(guess_from_context(&c).unwrap().idname, "Mesh");
        assert_eq!(guess_opname(&c, "WM_OT_save").unwrap().idname, "Window");
        assert_eq!(guess_opname(&c, "MESH_OT_subdivide").unwrap().idname, "Mesh");
        assert_eq!(guess_opname(&c, "UV_OT_unwrap").unwrap().idname, "Mesh");
        assert_eq!(guess_opname(&c, "VIEW3D_OT_select").unwrap().idname, "3D View");
        assert!(guess_opname(&c, "BOID_OT_x").is_none());
    }
    #[test]
    fn modifier_use() {
        let mut k = km("Window", SPACE_EMPTY);
        k.items.push(KeyMapItem { ctrl: 1, ..Default::default() });
        assert!(uses_event_modifier(&k, KM_CTRL));
        assert!(!uses_event_modifier(&k, 0));
        k.items[0].flag |= KMI_INACTIVE;
        assert!(!uses_event_modifier(&k, KM_CTRL));
    }
}

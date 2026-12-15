//! Toolbar tool-system (stand-in port).
//! Workspace/tool/brush/screen records are owned plain data; Python tool
//! definitions, RNA, gizmo groups and asset system are modelled as
//! lookup inputs and recorded actions. Key/mode/brush binding logic is real.
pub const ORIGINAL_PATH: &str = "source/blender/windowmanager/intern/wm_toolsystem.cc";
pub const ORIGINAL_LINES: u32 = 1358;
pub const STATUS: &str = "written-partial: Python ToolDef lookup, RNA, gizmo-group registry, asset/brush datablocks and message bus modelled as inputs/recorded actions";

pub const SPACE_EMPTY: i32 = 0;
pub const SPACE_VIEW3D: i32 = 1;
pub const SPACE_IMAGE: i32 = 6;
pub const SPACE_SEQ: i32 = 8;
pub const SPACE_NODE: i32 = 16;
pub const SPACE_TYPE_NUM: usize = 25;
pub const WM_TOOLSYSTEM_SPACE_MASK: i32 =
    (1 << SPACE_IMAGE) | (1 << SPACE_NODE) | (1 << SPACE_VIEW3D) | (1 << SPACE_SEQ);
pub const WM_TOOLSYSTEM_SPACE_MASK_MODE_FROM_SPACE: i32 = (1 << SPACE_IMAGE) | (1 << SPACE_SEQ);
pub const TOOLREF_FLAG_FALLBACK_KEYMAP: i32 = 1 << 0;
pub const TOOLREF_FLAG_USE_BRUSHES: i32 = 1 << 1;
pub const AREA_FLAG_ACTIVE_TOOL_UPDATE: i32 = 1 << 4;
pub const WM_GIZMOGROUPTYPE_TOOL_INIT: i32 = 1 << 7;
pub const WM_GIZMOGROUPTYPE_TOOL_FALLBACK_KEYMAP: i32 = 1 << 8;
pub const WM_CURSOR_DEFAULT: i32 = 0;
pub const SI_MODE_VIEW: i32 = 0;
pub const SI_MODE_PAINT: i32 = 1;
pub const SI_MODE_MASK: i32 = 2;
pub const SI_MODE_UV: i32 = 3;
// Context object modes (sequential from edit-mesh).
pub const CTX_MODE_EDIT_MESH: i32 = 0;
pub const CTX_MODE_EDIT_TEXT: i32 = 3;
pub const CTX_MODE_EDIT_GREASE_PENCIL: i32 = 8;
pub const CTX_MODE_SCULPT: i32 = 11;
pub const CTX_MODE_PAINT_WEIGHT: i32 = 12;
pub const CTX_MODE_PAINT_VERTEX: i32 = 13;
pub const CTX_MODE_PAINT_TEXTURE: i32 = 14;
pub const CTX_MODE_PARTICLE: i32 = 15;
pub const CTX_MODE_OBJECT: i32 = 16;
pub const CTX_MODE_PAINT_GPENCIL_LEGACY: i32 = 17;
pub const CTX_MODE_SCULPT_GPENCIL_LEGACY: i32 = 19;
pub const CTX_MODE_WEIGHT_GPENCIL_LEGACY: i32 = 20;
pub const CTX_MODE_VERTEX_GPENCIL_LEGACY: i32 = 21;
pub const CTX_MODE_SCULPT_CURVES: i32 = 22;
pub const CTX_MODE_PAINT_GREASE_PENCIL: i32 = 23;
pub const CTX_MODE_SCULPT_GREASE_PENCIL: i32 = 24;
pub const CTX_MODE_WEIGHT_GREASE_PENCIL: i32 = 25;
pub const CTX_MODE_VERTEX_GREASE_PENCIL: i32 = 26;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct BToolKey { pub space_type: i32, pub mode: i32 }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BToolRefRuntime {
    pub flag: i32, pub brush_type: i32, pub cursor: i32,
    pub gizmo_group: String, pub keymap_fallback: String, pub data_block: String,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct IdPropertyGroup { pub name: String, pub groups: Vec<IdPropertyGroup> }
impl IdPropertyGroup {
    pub fn get(&self, name: &str) -> Option<&IdPropertyGroup> {
        self.groups.iter().find(|g| g.name == name)
    }
    pub fn ensure_group(&mut self, name: &str) -> &mut IdPropertyGroup {
        if !self.groups.iter().any(|g| g.name == name) {
            self.groups.push(IdPropertyGroup { name: name.to_string(), groups: vec![] });
        }
        self.groups.iter_mut().find(|g| g.name == name).unwrap()
    }
    /// Merge missing groups from `other` without overwriting existing ones.
    pub fn merge_missing(&mut self, other: &IdPropertyGroup) {
        for g in &other.groups {
            if self.get(&g.name).is_none() { self.groups.push(g.clone()); }
        }
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BToolRef {
    pub space_type: i32, pub mode: i32, pub tag: i32,
    pub idname: String, pub idname_pending: String, pub idname_fallback: String,
    pub runtime: Option<BToolRefRuntime>,
    pub properties: Option<IdPropertyGroup>,
}
impl BToolRef {
    pub fn key(&self) -> BToolKey { BToolKey { space_type: self.space_type, mode: self.mode } }
}
#[derive(Clone, Debug, Default)]
pub struct WorkSpaceRec { pub id: u64, pub tools: Vec<BToolRef>, pub id_tag: i32 }
#[derive(Clone, Debug, Default)]
pub struct AreaRec {
    pub spacetype: i32, pub flag: i32,
    pub tool_key: Option<BToolKey>, pub is_tool_set: bool,
    pub image_mode: i32, pub seq_view: i32,
}
#[derive(Clone, Debug, Default)]
pub struct ScreenRec { pub areas: Vec<AreaRec> }
#[derive(Clone, Debug, Default)]
pub struct WindowRec {
    pub workspace_id: u64, pub screen: ScreenRec,
    pub addmousemove: bool, pub tag_cursor_refresh: bool,
}
/// Context snapshot the original reads through `bContext`.
#[derive(Clone, Copy, Debug, Default)]
pub struct ToolContext {
    pub has_workspace: bool, pub area_space_type: Option<i32>,
    pub area_mode: i32, pub view3d_mode: i32, pub background: bool,
    pub paint_mode_matches_tool: bool,
}
pub fn wm_toolsystem_mode_from_spacetype(
    space_type: i32, object_mode: Option<i32>, area: Option<&AreaRec>,
) -> i32 {
    match space_type {
        SPACE_VIEW3D => object_mode.unwrap_or(CTX_MODE_OBJECT),
        SPACE_IMAGE => area.map(|a| a.image_mode).unwrap_or(-1),
        SPACE_NODE => 0,
        SPACE_SEQ => area.map(|a| a.seq_view).unwrap_or(-1),
        _ => -1,
    }
}
pub fn wm_toolsystem_ref_find<'a>(workspace: &'a WorkSpaceRec, tkey: &BToolKey)
    -> Option<&'a BToolRef>
{
    debug_assert!((1 << tkey.space_type) & WM_TOOLSYSTEM_SPACE_MASK != 0);
    workspace.tools.iter().find(|t| t.space_type == tkey.space_type && t.mode == tkey.mode)
}
pub fn wm_toolsystem_runtime_find<'a>(workspace: &'a WorkSpaceRec, tkey: &BToolKey)
    -> Option<&'a BToolRefRuntime>
{
    wm_toolsystem_ref_find(workspace, tkey).and_then(|t| t.runtime.as_ref())
}
/// Ensure a ref exists (inserted at head). True when newly created.
pub fn wm_toolsystem_ref_ensure(workspace: &mut WorkSpaceRec, tkey: &BToolKey) -> bool {
    if wm_toolsystem_ref_find(workspace, tkey).is_some() { return false; }
    workspace.tools.insert(0, BToolRef {
        space_type: tkey.space_type, mode: tkey.mode, ..Default::default() });
    true
}
pub fn wm_toolsystem_ref_from_context<'a>(workspace: Option<&'a WorkSpaceRec>, ctx: &ToolContext)
    -> Option<&'a BToolRef>
{
    let workspace = workspace?;
    let space_type = ctx.area_space_type?;
    if (1 << space_type) & WM_TOOLSYSTEM_SPACE_MASK == 0 { return None; }
    wm_toolsystem_ref_find(workspace, &BToolKey { space_type, mode: ctx.area_mode })
}
pub fn wm_toolsystem_runtime_from_context<'a>(
    workspace: Option<&'a WorkSpaceRec>, ctx: &ToolContext,
) -> Option<&'a BToolRefRuntime> {
    wm_toolsystem_ref_from_context(workspace, ctx).and_then(|t| t.runtime.as_ref())
}
pub fn toolsystem_key_from_context_or_view3d(ctx: &ToolContext) -> BToolKey {
    if let Some(space_type) = ctx.area_space_type {
        if (1 << space_type) & WM_TOOLSYSTEM_SPACE_MASK != 0 {
            return BToolKey { space_type, mode: ctx.area_mode };
        }
    }
    BToolKey { space_type: SPACE_VIEW3D, mode: ctx.view3d_mode }
}
pub fn toolsystem_active_tool_from_context_or_view3d<'a>(
    workspace: Option<&'a WorkSpaceRec>, ctx: &ToolContext,
) -> Option<&'a BToolRef> {
    if let Some(space_type) = ctx.area_space_type {
        if (1 << space_type) & WM_TOOLSYSTEM_SPACE_MASK != 0 {
            return wm_toolsystem_ref_from_context(workspace, ctx);
        }
    }
    let workspace = workspace?;
    wm_toolsystem_ref_find(workspace,
        &BToolKey { space_type: SPACE_VIEW3D, mode: ctx.view3d_mode })
}
/// Recorded side effects of link/unlink/refresh operations.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ToolActions(pub Vec<String>);
impl ToolActions { fn push(&mut self, s: impl Into<String>) { self.0.push(s.into()); } }

pub fn toolsystem_unlink_ref(tref: &BToolRef, gizmo_group_exists: bool, actions: &mut ToolActions) {
    if let Some(rt) = &tref.runtime {
        if !rt.gizmo_group.is_empty() && gizmo_group_exists {
            actions.push(format!("gizmo_group_remove_by_tool:{}", rt.gizmo_group));
        }
    }
}
pub fn wm_toolsystem_unlink(
    workspace: &WorkSpaceRec, tkey: &BToolKey, gizmo_group_exists: bool, actions: &mut ToolActions,
) {
    if let Some(tref) = wm_toolsystem_ref_find(workspace, tkey) {
        if tref.runtime.is_some() { toolsystem_unlink_ref(tref, gizmo_group_exists, actions); }
    }
}
// ---- Brush bindings ----
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NamedBrushBinding { pub name: String, pub brush_asset_reference: Option<String> }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PaintRec {
    pub brush: Option<String>,
    pub brush_asset_reference: Option<String>,
    pub main_brush_asset_reference: Option<String>,
    pub bindings: Vec<NamedBrushBinding>,
    pub asset_category: String,
}
/// Enum item (value, identifier) pairs for a paint mode, supplied by caller.
pub fn brush_type_identifier_get<'a>(brush_type: i32, type_enum: &[(i32, &'a str)]) -> &'a str {
    type_enum.iter().find(|(v, _)| *v == brush_type).map(|(_, id)| *id).unwrap_or("")
}
pub fn brush_type_matches_active_tool(
    active_tool: Option<&BToolRef>, brush_type: i32, background: bool,
) -> bool {
    let Some(tool) = active_tool else { debug_assert!(background); return false };
    let Some(rt) = &tool.runtime else { debug_assert!(background); return false };
    if rt.flag & TOOLREF_FLAG_USE_BRUSHES == 0 { return false; }
    rt.brush_type == brush_type
}
pub fn toolsystem_brush_type_binding_lookup<'a>(paint: &'a PaintRec, name: &str)
    -> Option<&'a NamedBrushBinding>
{
    paint.bindings.iter().find(|b| b.name == name)
}
pub fn toolsystem_main_brush_binding_update_from_active(
    paint: &mut PaintRec, weak_reference_of_brush: Option<String>,
) {
    paint.main_brush_asset_reference = None;
    if paint.brush.is_some() { paint.main_brush_asset_reference = weak_reference_of_brush; }
}
pub fn toolsystem_brush_type_binding_update(
    paint: &mut PaintRec, brush_type: i32, type_enum: &[(i32, &str)],
) {
    if paint.brush.is_none() { return; }
    let name = brush_type_identifier_get(brush_type, type_enum);
    if name.is_empty() { return; }
    let reference = paint.brush_asset_reference.clone();
    if let Some(existing) = paint.bindings.iter_mut().find(|b| b.name == name) {
        existing.brush_asset_reference = reference;
    } else {
        paint.bindings.insert(0, NamedBrushBinding {
            name: name.to_string(), brush_asset_reference: reference });
    }
}
pub struct ActivateBrushInputs<'a> {
    pub can_use_brush: bool,
    pub brush_type: Option<i32>,
    pub type_enum: &'a [(i32, &'a str)],
    pub brush_set_succeeds: bool,
    pub background: bool,
}
/// Switch to a compatible tool if needed, set the brush, then record the
/// binding for the (possibly new) active tool.
pub fn wm_toolsystem_activate_brush_and_tool(
    paint: &mut PaintRec, brush: &str, active_tool: Option<&BToolRef>,
    inp: &ActivateBrushInputs, actions: &mut ToolActions,
) -> bool {
    if !inp.can_use_brush { return false; }
    match inp.brush_type {
        None => actions.push("set_tool_by_id:builtin.brush"),
        Some(bt) if !brush_type_matches_active_tool(active_tool, bt, inp.background) => {
            let name = brush_type_identifier_get(bt, inp.type_enum);
            actions.push(format!("set_tool_by_brush_type:{name}"));
        }
        _ => {}
    }
    if !inp.brush_set_succeeds { return false; }
    paint.brush = Some(brush.to_string());
    let Some(rt) = active_tool.and_then(|t| t.runtime.as_ref()) else {
        debug_assert!(inp.background); return false;
    };
    if rt.brush_type == -1 {
        let weak = paint.brush_asset_reference.clone();
        toolsystem_main_brush_binding_update_from_active(paint, weak);
    } else {
        toolsystem_brush_type_binding_update(paint, rt.brush_type, inp.type_enum);
    }
    true
}
/// Particle-mode brush activation across windows using this workspace.
pub fn toolsystem_brush_activate_from_toolref_for_object_particle(
    tref: &BToolRef, hair_brush_items: &[(i32, &str)],
    window_workspace_ids: &[u64], workspace_id: u64,
) -> Vec<(usize, i32)> {
    let Some(rt) = &tref.runtime else { return vec![] };
    if rt.data_block.is_empty() { return vec![]; }
    let Some((value, _)) = hair_brush_items.iter().find(|(_, id)| *id == rt.data_block)
        else { return vec![] };
    window_workspace_ids.iter().enumerate()
        .filter(|(_, id)| **id == workspace_id)
        .map(|(i, _)| (i, *value)).collect()
}
pub fn wm_toolsystem_last_brush_asset_from_brush_type(
    paint: Option<&PaintRec>, brush_type: i32, type_enum: &[(i32, &str)],
    default_reference: Option<String>,
) -> Option<String> {
    let paint = paint?;
    if brush_type != -1 {
        let name = brush_type_identifier_get(brush_type, type_enum);
        if let Some(binding) = toolsystem_brush_type_binding_lookup(paint, name) {
            if binding.brush_asset_reference.is_some() {
                return binding.brush_asset_reference.clone();
            }
        }
        return default_reference;
    }
    if paint.main_brush_asset_reference.is_some() {
        return paint.main_brush_asset_reference.clone();
    }
    default_reference
}
/// Which paint activation path a tool triggers, if any.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BrushActivation { Particle, ObjectPaint, None }
pub fn toolsystem_brush_activate_from_toolref(tref: &BToolRef) -> BrushActivation {
    debug_assert!(tref.runtime.as_ref().map(|r| r.flag & TOOLREF_FLAG_USE_BRUSHES != 0)
        .unwrap_or(false));
    if tref.space_type == SPACE_VIEW3D {
        if tref.mode == CTX_MODE_PARTICLE { BrushActivation::Particle }
        else { BrushActivation::ObjectPaint }
    } else if tref.space_type == SPACE_IMAGE && tref.mode == SI_MODE_PAINT {
        BrushActivation::ObjectPaint
    } else { BrushActivation::None }
}
/// Texture-paint tools mirror between 3D view and image editor.
pub fn toolsystem_brush_sync_for_texture_paint(tref: &BToolRef) -> Option<BToolKey> {
    if tref.space_type == SPACE_VIEW3D && tref.mode == CTX_MODE_PAINT_TEXTURE {
        Some(BToolKey { space_type: SPACE_IMAGE, mode: SI_MODE_PAINT })
    } else if tref.space_type == SPACE_IMAGE && tref.mode == SI_MODE_PAINT {
        Some(BToolKey { space_type: SPACE_VIEW3D, mode: CTX_MODE_PAINT_TEXTURE })
    } else { None }
}
pub fn toolsystem_brush_clear_paint_reference(
    window_workspace_ids: &[u64], workspace_id: u64, paint_present: &[bool],
) -> Vec<usize> {
    window_workspace_ids.iter().enumerate()
        .filter(|(i, id)| **id == workspace_id && paint_present.get(*i).copied().unwrap_or(false))
        .map(|(i, _)| i).collect()
}
pub struct GizmoGroupInfo { pub exists: bool, pub flag: i32, pub ensure_succeeds: bool }
pub fn toolsystem_ref_link(
    tref: &BToolRef, gizmo: &GizmoGroupInfo, actions: &mut ToolActions,
) {
    let Some(rt) = &tref.runtime else { return };
    if !rt.gizmo_group.is_empty() {
        if gizmo.exists {
            if gizmo.flag & WM_GIZMOGROUPTYPE_TOOL_INIT == 0 && !gizmo.ensure_succeeds {
                actions.push(format!("gizmo_config_tag_group_type_init:{}", rt.gizmo_group));
            }
        } else {
            actions.push(format!("warn_widget_not_found:{}", rt.gizmo_group));
        }
    }
    if rt.flag & TOOLREF_FLAG_USE_BRUSHES != 0 {
        actions.push(format!("brush_activate:{:?}", toolsystem_brush_activate_from_toolref(tref)));
        if let Some(other) = toolsystem_brush_sync_for_texture_paint(tref) {
            actions.push(format!("brush_sync_pending:{}:{}", other.space_type, other.mode));
        }
    } else {
        actions.push("brush_clear_paint_reference");
    }
}
pub fn toolsystem_refresh_ref(tref: &BToolRef, gizmo: &GizmoGroupInfo, actions: &mut ToolActions) {
    if tref.runtime.is_none() { return; }
    toolsystem_ref_link(tref, gizmo, actions);
}
pub fn wm_toolsystem_refresh(
    workspace: &WorkSpaceRec, tkey: &BToolKey, gizmo: &GizmoGroupInfo, actions: &mut ToolActions,
) {
    if let Some(tref) = wm_toolsystem_ref_find(workspace, tkey) {
        toolsystem_refresh_ref(tref, gizmo, actions);
    }
}
pub fn wm_toolsystem_unlink_all(
    workspace: &mut WorkSpaceRec, gizmo_group_exists: bool, actions: &mut ToolActions,
) {
    for t in &mut workspace.tools { t.tag = 0; }
    for t in &mut workspace.tools {
        if t.runtime.is_some() && t.tag == 0 {
            toolsystem_unlink_ref(t, gizmo_group_exists, actions);
            t.tag = 1;
        }
    }
}
pub fn wm_toolsystem_refresh_all(
    workspace: &WorkSpaceRec, gizmo: &GizmoGroupInfo, actions: &mut ToolActions,
) {
    for t in &workspace.tools { toolsystem_refresh_ref(t, gizmo, actions); }
}
/// Reinit each distinct tool used by the window's areas once (tag-guarded).
pub fn wm_toolsystem_reinit_all(
    workspace: &mut WorkSpaceRec, area_keys: &[BToolKey], actions: &mut ToolActions,
) {
    for tkey in area_keys {
        if (1 << tkey.space_type) & WM_TOOLSYSTEM_SPACE_MASK == 0 { continue; }
        if let Some(t) = workspace.tools.iter_mut()
            .find(|t| t.space_type == tkey.space_type && t.mode == tkey.mode)
        {
            if t.tag == 0 {
                actions.push(format!("reinit:{}:{}", t.space_type, t.mode));
                t.tag = 1;
            }
        }
    }
}
/// Install a runtime definition as the active tool for a ref.
pub fn wm_toolsystem_ref_set_from_runtime(
    tref: &mut BToolRef, tref_rt: &BToolRefRuntime, idname: &str,
    gizmo_fallback_keymap: bool, has_window: bool, actions: &mut ToolActions,
) {
    if tref.runtime.is_some() { actions.push("unlink_previous"); }
    if has_window { actions.push("tooltip_clear"); }
    tref.idname = idname.to_string();
    tref.idname_pending.clear();
    tref.runtime = Some(tref_rt.clone());
    let mut use_fallback = false;
    if !tref.idname_fallback.is_empty() || !tref_rt.keymap_fallback.is_empty() {
        if tref_rt.flag & TOOLREF_FLAG_FALLBACK_KEYMAP != 0 { use_fallback = true; }
        else if !tref_rt.gizmo_group.is_empty() && gizmo_fallback_keymap { use_fallback = true; }
    }
    if !use_fallback {
        tref.idname_fallback.clear();
        if let Some(rt) = &mut tref.runtime { rt.keymap_fallback.clear(); }
    }
    actions.push("ref_link");
    actions.push("refresh_screen_from_active_tool");
    if has_window { actions.push("cursor_refresh"); }
    actions.push("msg_publish_tools");
}
/// Particle tool idname follows the scene's current hair brush.
pub fn wm_toolsystem_ref_sync_from_context(
    tref: &mut BToolRef, particle_edit_active: bool,
    current_brush: Option<(i32, &str, &str)>, // value, identifier, name
) {
    let Some(rt) = &mut tref.runtime else { return };
    if rt.data_block.is_empty() { return; }
    if tref.space_type == SPACE_VIEW3D && tref.mode == CTX_MODE_PARTICLE && particle_edit_active {
        if let Some((_, identifier, name)) = current_brush {
            if rt.data_block != identifier {
                rt.data_block = identifier.to_string();
                tref.idname = format!("builtin_brush.{name}");
            }
        }
    }
}
pub fn wm_toolsystem_init(workspaces: &mut [WorkSpaceRec]) {
    for ws in workspaces { for t in &mut ws.tools { t.runtime = None; } }
}
pub fn toolsystem_key_ensure_check(tkey: &BToolKey) -> bool {
    match tkey.space_type {
        SPACE_VIEW3D | SPACE_NODE | SPACE_SEQ => true,
        SPACE_IMAGE => matches!(tkey.mode, SI_MODE_PAINT | SI_MODE_UV | SI_MODE_VIEW | SI_MODE_MASK),
        _ => false,
    }
}
pub fn wm_toolsystem_key_from_context(
    area: Option<&AreaRec>, object_mode: Option<i32>,
) -> Option<BToolKey> {
    let area = area?;
    let mode = wm_toolsystem_mode_from_spacetype(area.spacetype, object_mode, Some(area));
    if mode != -1 { Some(BToolKey { space_type: area.spacetype, mode }) } else { None }
}
/// Refresh one area's tool pointer; true when it changed.
pub fn wm_toolsystem_refresh_screen_area(
    workspace: &WorkSpaceRec, area: &mut AreaRec, object_mode: Option<i32>,
) -> bool {
    let prev_set = area.is_tool_set;
    let prev_key = area.tool_key;
    area.tool_key = None;
    area.is_tool_set = true;
    let mode = wm_toolsystem_mode_from_spacetype(area.spacetype, object_mode, Some(area));
    for t in &workspace.tools {
        if t.space_type == area.spacetype && t.mode == mode {
            area.tool_key = Some(t.key()); break;
        }
    }
    !(prev_set && prev_key == area.tool_key)
}
pub fn wm_toolsystem_refresh_screen_window(
    workspace: &WorkSpaceRec, screen: &mut ScreenRec, object_mode: Option<i32>,
) {
    let mut has_tools = [false; SPACE_TYPE_NUM];
    for t in &workspace.tools {
        if (0..SPACE_TYPE_NUM as i32).contains(&t.space_type) {
            has_tools[t.space_type as usize] = true;
        }
    }
    for area in &mut screen.areas {
        area.tool_key = None; area.is_tool_set = true;
        if (0..SPACE_TYPE_NUM as i32).contains(&area.spacetype)
            && has_tools[area.spacetype as usize]
        {
            wm_toolsystem_refresh_screen_area(workspace, area, object_mode);
        }
    }
}
pub fn toolsystem_default_tool(tkey: &BToolKey) -> &'static str {
    match tkey.space_type {
        SPACE_VIEW3D => match tkey.mode {
            CTX_MODE_SCULPT | CTX_MODE_PAINT_VERTEX | CTX_MODE_PAINT_WEIGHT
            | CTX_MODE_PAINT_TEXTURE | CTX_MODE_PAINT_GPENCIL_LEGACY
            | CTX_MODE_PAINT_GREASE_PENCIL | CTX_MODE_SCULPT_GPENCIL_LEGACY
            | CTX_MODE_SCULPT_GREASE_PENCIL | CTX_MODE_WEIGHT_GPENCIL_LEGACY
            | CTX_MODE_WEIGHT_GREASE_PENCIL | CTX_MODE_VERTEX_GPENCIL_LEGACY
            | CTX_MODE_VERTEX_GREASE_PENCIL | CTX_MODE_SCULPT_CURVES => "builtin.brush",
            CTX_MODE_PARTICLE => "builtin_brush.Comb",
            CTX_MODE_EDIT_TEXT => "builtin.select_text",
            CTX_MODE_EDIT_GREASE_PENCIL => "builtin.select_lasso",
            _ => "builtin.select_box",
        },
        SPACE_IMAGE => match tkey.mode {
            SI_MODE_PAINT => "builtin.brush",
            SI_MODE_VIEW => "builtin.sample",
            SI_MODE_MASK => "builtin.select_box",
            _ => "builtin.select_box",
        },
        _ => "builtin.select_box",
    }
}
/// Pending-id request: no-op when already current/pending, otherwise store
/// and flag areas using this ref for update. True when stored.
pub fn toolsystem_ref_set_by_id_pending(
    tref: &mut BToolRef, idname_pending: &str, screens: &mut [ScreenRec],
) -> bool {
    debug_assert!(!idname_pending.is_empty());
    let this_match = tref.idname == idname_pending;
    if !tref.idname_pending.is_empty() {
        if tref.idname_pending == idname_pending { return false; }
        if this_match { tref.idname_pending.clear(); return false; }
    } else if this_match { return false; }
    tref.idname_pending = idname_pending.to_string();
    let key = tref.key();
    for screen in screens {
        for area in &mut screen.areas {
            if area.tool_key == Some(key) {
                area.tool_key = None;
                area.is_tool_set = false;
                area.flag |= AREA_FLAG_ACTIVE_TOOL_UPDATE;
            }
        }
    }
    true
}
pub fn toolsystem_reinit_with_toolref(tref: &mut BToolRef) -> String {
    let idname = if !tref.idname_pending.is_empty() {
        tref.idname_pending.clone()
    } else { tref.idname.clone() };
    tref.idname_pending.clear();
    idname
}
pub fn toolsystem_reinit_ensure_toolref(
    workspace: &mut WorkSpaceRec, tkey: &BToolKey, default_tool: Option<&str>,
) -> String {
    if wm_toolsystem_ref_ensure(workspace, tkey) {
        let name = default_tool.unwrap_or_else(|| toolsystem_default_tool(tkey)).to_string();
        if let Some(t) = workspace.tools.iter_mut()
            .find(|t| t.space_type == tkey.space_type && t.mode == tkey.mode)
        { t.idname = name; }
    }
    let t = workspace.tools.iter_mut()
        .find(|t| t.space_type == tkey.space_type && t.mode == tkey.mode).unwrap();
    toolsystem_reinit_with_toolref(t)
}
pub fn wm_toolsystem_active_tool_is_brush(
    workspace: Option<&WorkSpaceRec>, ctx: &ToolContext,
) -> bool {
    wm_toolsystem_runtime_from_context(workspace, ctx)
        .map(|rt| rt.flag & TOOLREF_FLAG_USE_BRUSHES != 0).unwrap_or(false)
}
pub fn wm_toolsystem_active_tool_has_custom_cursor(
    workspace: Option<&WorkSpaceRec>, ctx: &ToolContext,
) -> bool {
    wm_toolsystem_runtime_from_context(workspace, ctx)
        .map(|rt| rt.cursor != WM_CURSOR_DEFAULT).unwrap_or(false)
}
// ---- Tool properties (IDProperty groups) ----
pub fn wm_toolsystem_ref_properties_get_idprops(tref: &BToolRef)
    -> Option<&IdPropertyGroup>
{
    tref.properties.as_ref().and_then(|g| g.get(&tref.idname))
}
pub fn wm_toolsystem_ref_properties_ensure_idprops(tref: &mut BToolRef)
    -> &mut IdPropertyGroup
{
    if tref.properties.is_none() {
        tref.properties = Some(IdPropertyGroup::default());
    }
    let idname = tref.idname.clone();
    tref.properties.as_mut().unwrap().ensure_group(&idname)
}
pub fn wm_toolsystem_ref_properties_get_ex(tref: &BToolRef, idname: &str) -> bool {
    wm_toolsystem_ref_properties_get_idprops(tref)
        .map(|g| g.get(idname).is_some()).unwrap_or(false)
}
pub fn wm_toolsystem_ref_properties_ensure_ex(tref: &mut BToolRef, idname: &str) {
    wm_toolsystem_ref_properties_ensure_idprops(tref).ensure_group(idname);
}
/// Keymap-item properties win over tool properties for the same operator.
pub fn wm_toolsystem_ref_properties_init_for_keymap(
    tref: &BToolRef, operator_idname: &str,
    dst: Option<IdPropertyGroup>,
) -> IdPropertyGroup {
    let mut dst = dst.unwrap_or_else(|| IdPropertyGroup {
        name: "wmOpItemProp".to_string(), groups: vec![] });
    if let Some(group) = wm_toolsystem_ref_properties_get_idprops(tref) {
        if let Some(prop) = group.get(operator_idname) {
            dst.merge_missing(prop);
        }
    }
    dst
}
#[cfg(test)]
mod tests {
    use super::*;
    fn ws_with_tool() -> WorkSpaceRec {
        let mut ws = WorkSpaceRec { id: 1, tools: vec![], id_tag: 0 };
        assert!(wm_toolsystem_ref_ensure(&mut ws,
            &BToolKey { space_type: SPACE_VIEW3D, mode: CTX_MODE_SCULPT }));
        assert!(!wm_toolsystem_ref_ensure(&mut ws,
            &BToolKey { space_type: SPACE_VIEW3D, mode: CTX_MODE_SCULPT }));
        ws.tools[0].idname = "builtin.brush".into();
        ws.tools[0].runtime = Some(BToolRefRuntime {
            flag: TOOLREF_FLAG_USE_BRUSHES, brush_type: 3, ..Default::default() });
        ws
    }
    #[test] fn find_and_context() {
        let ws = ws_with_tool();
        let ctx = ToolContext { has_workspace: true, area_space_type: Some(SPACE_VIEW3D),
            area_mode: CTX_MODE_SCULPT, view3d_mode: CTX_MODE_OBJECT, ..Default::default() };
        assert_eq!(wm_toolsystem_ref_from_context(Some(&ws), &ctx).unwrap().idname, "builtin.brush");
        assert!(wm_toolsystem_active_tool_is_brush(Some(&ws), &ctx));
        let fallback = ToolContext { area_space_type: Some(3), ..ctx };
        assert_eq!(toolsystem_key_from_context_or_view3d(&fallback).space_type, SPACE_VIEW3D);
    }
    #[test] fn brush_bindings() {
        let enum_items = [(3, "DRAW"), (4, "SMOOTH")];
        let mut paint = PaintRec { brush: Some("b".into()),
            brush_asset_reference: Some("ref-b".into()), ..Default::default() };
        toolsystem_brush_type_binding_update(&mut paint, 3, &enum_items);
        assert_eq!(toolsystem_brush_type_binding_lookup(&paint, "DRAW")
            .unwrap().brush_asset_reference.as_deref(), Some("ref-b"));
        assert_eq!(wm_toolsystem_last_brush_asset_from_brush_type(
            Some(&paint), 3, &enum_items, None).as_deref(), Some("ref-b"));
        assert_eq!(brush_type_identifier_get(99, &enum_items), "");
    }
    #[test] fn defaults_and_pending() {
        assert_eq!(toolsystem_default_tool(&BToolKey {
            space_type: SPACE_VIEW3D, mode: CTX_MODE_PARTICLE }), "builtin_brush.Comb");
        assert_eq!(toolsystem_default_tool(&BToolKey {
            space_type: SPACE_IMAGE, mode: SI_MODE_VIEW }), "builtin.sample");
        let mut ws = WorkSpaceRec::default();
        let name = toolsystem_reinit_ensure_toolref(&mut ws,
            &BToolKey { space_type: SPACE_NODE, mode: 0 }, None);
        assert_eq!(name, "builtin.select_box");
        let mut screens = vec![ScreenRec { areas: vec![AreaRec {
            spacetype: SPACE_NODE, tool_key: Some(BToolKey { space_type: SPACE_NODE, mode: 0 }),
            is_tool_set: true, ..Default::default() }] }];
        assert!(toolsystem_ref_set_by_id_pending(&mut ws.tools[0], "builtin.lasso", &mut screens));
        assert_eq!(screens[0].areas[0].flag & AREA_FLAG_ACTIVE_TOOL_UPDATE,
            AREA_FLAG_ACTIVE_TOOL_UPDATE);
        assert!(!toolsystem_ref_set_by_id_pending(&mut ws.tools[0], "builtin.lasso", &mut screens));
    }
    #[test] fn properties_groups() {
        let mut tref = BToolRef { idname: "builtin.brush".into(), ..Default::default() };
        wm_toolsystem_ref_properties_ensure_ex(&mut tref, "WM_OT_brush");
        assert!(wm_toolsystem_ref_properties_get_ex(&tref, "WM_OT_brush"));
        assert!(!wm_toolsystem_ref_properties_get_ex(&tref, "WM_OT_other"));
    }
}

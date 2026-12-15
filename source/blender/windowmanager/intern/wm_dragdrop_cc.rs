//! Rust port of upstream Blender file `source/blender/windowmanager/intern/wm_dragdrop.cc` (commit 7d892b4e).
//! Window-manager logic over stand-in window/event/context records;
//! GHOST/platform/UI/RNA effects are recorded as actions, never performed.
#![allow(dead_code)]
pub const ORIGINAL_PATH: &str = "source/blender/windowmanager/intern/wm_dragdrop.cc";
pub const ORIGINAL_LINES: u32 = 1439;
pub const STATUS: &str = "written-partial: asset-system import, RNA operator props, UI draw of icon/tooltip";

//! Drag & drop: drop-box maps per (space, region), drag payloads by type,
//! active-dropbox polling (region, then area, then window handlers),
//! path/asset/string accessors and draw-item naming.
pub const WM_DRAG_ID: i8 = 0; pub const WM_DRAG_ASSET: i8 = 1; pub const WM_DRAG_ASSET_LIST: i8 = 2;
pub const WM_DRAG_RNA: i8 = 3; pub const WM_DRAG_PATH: i8 = 4; pub const WM_DRAG_NAME: i8 = 5;
pub const WM_DRAG_STRING: i8 = 6; pub const WM_DRAG_COLOR: i8 = 7; pub const WM_DRAG_DATASTACK: i8 = 8;
pub const WM_DRAG_ASSET_CATALOG: i8 = 9; pub const WM_DRAG_GREASE_PENCIL_LAYER: i8 = 10;
pub const WM_DRAG_GREASE_PENCIL_GROUP: i8 = 11; pub const WM_DRAG_NODE_TREE_INTERFACE: i8 = 12;
pub const WM_DRAG_BONE_COLLECTION: i8 = 13; pub const WM_DRAG_SHAPE_KEY: i8 = 14;
pub const WM_DRAG_DYNAMIC_OVERRIDE_RULE: i8 = 15;
pub const WM_DRAG_NOP: u32 = 0; pub const WM_DRAG_FREE_DATA: u32 = 1;
pub const FILE_TYPE_BLENDER: i32 = 1 << 2; pub const FILE_TYPE_IMAGE: i32 = 1 << 4;
pub const FILE_TYPE_TEXT: i32 = 1 << 9; pub const FILE_TYPE_ASSET: i32 = 1 << 28;
pub fn path_extension_type(path: &str) -> i32 {
    let ext = path.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
    match ext.as_str() { "blend" => FILE_TYPE_BLENDER,
        "png" | "jpg" | "jpeg" | "tga" | "bmp" | "tif" | "tiff" | "exr" | "hdr" => FILE_TYPE_IMAGE,
        "txt" | "py" | "osl" | "glsl" | "md" => FILE_TYPE_TEXT, _ => 0 }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WmDragPath { pub paths: Vec<String>, pub file_types: Vec<i32>,
    pub file_types_bit_flag: i32, pub tooltip: String }
pub fn create_path_data(paths: &[&str]) -> WmDragPath {
    debug_assert!(!paths.is_empty());
    let mut d = WmDragPath::default();
    for p in paths { let t = path_extension_type(p); d.paths.push(p.to_string());
        d.file_types_bit_flag |= t; d.file_types.push(t); }
    d.tooltip = if d.paths.len() > 1 { format!("Dragging {} files", d.paths.len()) } else { d.paths[0].clone() };
    d
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WmDragAsset { pub name: String, pub idcode: i32, pub will_import_linked: bool,
    pub will_import_packed: bool, pub is_online_only: bool, pub path_exists: Option<bool> }
#[derive(Clone, Debug, PartialEq)]
pub enum DragPayload { None, Ids(Vec<(String, i32)>), Asset(WmDragAsset), AssetList(Vec<WmDragAsset>),
    Path(WmDragPath), Name(String), Text(String), Color([f32; 4]), Catalog(String), Other(String) }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ActiveDropState { pub active_dropbox: Option<String>, pub tooltip: String,
    pub disabled_info: Option<String>, pub has_ui_context: bool }
#[derive(Clone, Debug, PartialEq)]
pub struct WmDrag { pub icon: i32, pub drag_type: i8, pub flags: u32, pub payload: DragPayload,
    pub preview_icon_id: i32, pub imbuf_size: Option<[i32; 2]>, pub imbuf_scale: f32,
    pub drop_state: ActiveDropState, pub ids: Vec<(String, i32, Option<String>)> }
impl WmDrag {
    pub fn data_create(icon: i32, drag_type: i8, payload: DragPayload, flags: u32) -> Self {
        let mut flags = flags;
        // Owned payload kinds free their data with the drag upstream.
        if matches!(drag_type, WM_DRAG_PATH | WM_DRAG_STRING | WM_DRAG_ASSET | WM_DRAG_ASSET_LIST) { flags |= WM_DRAG_FREE_DATA; }
        Self { icon, drag_type, flags, payload, preview_icon_id: 0, imbuf_size: None,
            imbuf_scale: 1.0, drop_state: ActiveDropState::default(), ids: Vec::new() }
    }
    pub fn get_single_path(&self) -> Option<&str> {
        if self.drag_type != WM_DRAG_PATH { return None; }
        match &self.payload { DragPayload::Path(d) => d.paths.first().map(|s| s.as_str()), _ => None }
    }
    pub fn get_single_path_typed(&self, file_type: i32) -> Option<&str> {
        if self.drag_type != WM_DRAG_PATH { return None; }
        match &self.payload { DragPayload::Path(d) => d.file_types.iter().position(|t| t & file_type != 0)
            .map(|i| d.paths[i].as_str()), _ => None }
    }
    pub fn has_path_file_type(&self, file_type: i32) -> bool {
        if self.drag_type != WM_DRAG_PATH { return false; }
        match &self.payload { DragPayload::Path(d) => d.file_types_bit_flag & file_type != 0, _ => false }
    }
    pub fn get_paths(&self) -> &[String] {
        if self.drag_type != WM_DRAG_PATH { return &[]; }
        match &self.payload { DragPayload::Path(d) => &d.paths, _ => &[] }
    }
    pub fn get_path_file_type(&self) -> i32 {
        if self.drag_type != WM_DRAG_PATH { return 0; }
        match &self.payload { DragPayload::Path(d) => d.file_types.first().copied().unwrap_or(0), _ => 0 }
    }
    pub fn get_string(&self) -> &str {
        debug_assert_eq!(self.drag_type, WM_DRAG_STRING);
        match &self.payload { DragPayload::Text(s) => s, _ => "" }
    }
    pub fn get_string_firstline(&self) -> &str {
        let s = self.get_string(); s.split('\n').next().unwrap_or(s)
    }
    pub fn add_local_id(&mut self, name: &str, idcode: i32, from_parent: Option<&str>) {
        self.ids.push((name.into(), idcode, from_parent.map(|s| s.into())));
    }
    pub fn is_id_type(&self, idcode: i32) -> bool { self.ids.iter().any(|i| i.1 == idcode) }
    pub fn get_asset_data(&self, idcode: i32) -> Option<&WmDragAsset> {
        match &self.payload { DragPayload::Asset(a) if idcode == 0 || a.idcode == idcode => Some(a),
            DragPayload::AssetList(list) => list.iter().find(|a| idcode == 0 || a.idcode == idcode), _ => None }
    }
    pub fn asset_will_import_linked(&self) -> bool { self.get_asset_data(0).map(|a| a.will_import_linked).unwrap_or(false) }
    pub fn asset_will_import_packed(&self) -> bool { self.get_asset_data(0).map(|a| a.will_import_packed).unwrap_or(false) }
    pub fn asset_path_exists(&self) -> Option<bool> { self.get_asset_data(0).and_then(|a| a.path_exists) }
    pub fn get_item_name(&self) -> String {
        match self.drag_type {
            WM_DRAG_ID => { let n = self.ids.len();
                if n == 1 { self.ids[0].0.clone() }
                else if n > 1 { format!("{n} items") } else { String::new() } }
            WM_DRAG_ASSET => self.get_asset_data(0).map(|a| a.name.clone()).unwrap_or_default(),
            WM_DRAG_PATH => match &self.payload { DragPayload::Path(d) => d.tooltip.clone(), _ => String::new() },
            WM_DRAG_NAME => match &self.payload { DragPayload::Name(s) => s.clone(), _ => String::new() },
            _ => String::new(),
        }
    }
    pub fn imbuf_icon_size(&self) -> Option<[i32; 2]> {
        self.imbuf_size.map(|s| [(s[0] as f32 * self.imbuf_scale).round() as i32,
                                  (s[1] as f32 * self.imbuf_scale).round() as i32])
    }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WmDropBox { pub opname: String, pub poll_ok: bool, pub operator_poll_ok: bool,
    pub tooltip: Option<String>, pub operator_name: String, pub disabled_hint: Option<String>,
    pub has_on_enter: bool, pub has_on_exit: bool, pub has_on_drag_start: bool, pub timer: bool }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DropBoxMap { pub idname: String, pub spaceid: i16, pub regionid: i16, pub dropboxes: Vec<WmDropBox> }
#[derive(Clone, Debug, PartialEq)]
pub enum DragAction { Prefetch { drag_type: i8 }, OnDragStart(String), OnEnter(String), OnExit(String),
    TimerRemove(String), OperatorCall(String), FreeData(i8), DrawIcon { xy: [i32; 2] },
    DrawItemName { name: String, xy: [i32; 2] }, DrawTooltip { text: String, xy: [i32; 2] },
    DrawRedAlert { text: String, xy: [i32; 2] }, TagRedraw }
#[derive(Clone, Debug, Default)]
pub struct DragDropSystem { pub maps: Vec<DropBoxMap>, pub prefetch: Vec<i8>, pub actions: Vec<DragAction> }
impl DragDropSystem {
    pub fn dropboxmap_find(&mut self, idname: &str, spaceid: i16, regionid: i16) -> usize {
        if let Some(i) = self.maps.iter().position(|m| m.spaceid == spaceid && m.regionid == regionid && m.idname == idname) { return i; }
        self.maps.push(DropBoxMap { idname: idname.into(), spaceid, regionid, dropboxes: Vec::new() });
        self.maps.len() - 1
    }
    pub fn dropbox_add(&mut self, map: usize, drop: WmDropBox, operator_exists: bool) -> bool {
        if !operator_exists { return false; }
        self.maps[map].dropboxes.push(drop); true
    }
    pub fn prefetch_handler_add(&mut self, drag_type: i8) { self.prefetch.push(drag_type); }
    pub fn dropbox_update_ot(&mut self, known_operators: &[&str]) {
        for m in &mut self.maps { for d in &mut m.dropboxes {
            if !known_operators.contains(&d.opname.as_str()) { d.operator_poll_ok = false; } } }
    }
    pub fn dropbox_free(&mut self) { self.maps.clear(); }
    /// wm_dropbox_invoke: prefetch handlers, then on_drag_start for visible maps.
    pub fn dropbox_invoke(&mut self, drag: &WmDrag, visible: &[(i16, i16)]) {
        for t in &self.prefetch { if *t == drag.drag_type { self.actions.push(DragAction::Prefetch { drag_type: *t }); } }
        for m in &self.maps {
            if !visible.contains(&(m.spaceid, m.regionid)) { continue; }
            for d in &m.dropboxes { if d.has_on_drag_start { self.actions.push(DragAction::OnDragStart(d.opname.clone())); } }
        }
    }
    fn dropbox_active_in<'a>(&self, boxes: &'a [WmDropBox], drag: &mut WmDrag) -> Option<&'a WmDropBox> {
        for drop in boxes {
            if !drop.poll_ok { continue; }
            if drop.operator_poll_ok {
                drag.drop_state.tooltip = drop.tooltip.clone().unwrap_or_else(|| drop.operator_name.clone());
                return Some(drop);
            }
            if let Some(hint) = &drop.disabled_hint { drag.drop_state.disabled_info = Some(hint.clone()); }
        }
        None
    }
    pub fn global_poll(&self, drag: &WmDrag, has_single_asset: bool) -> (bool, Option<String>) {
        if let Some(a) = drag.get_asset_data(0) { if a.is_online_only { return (false, Some("Online asset".into())); } }
        if !drag.asset_path_exists().unwrap_or(true) {
            if drag.drag_type == WM_DRAG_ASSET_LIST && has_single_asset { return (false, None); }
            return (false, Some("Asset path does not exist".into()));
        }
        (true, None)
    }
    /// Region handlers first, then area, then window.
    pub fn dropbox_active(&self, drag: &mut WmDrag, region: &[WmDropBox], area: &[WmDropBox], window: &[WmDropBox], has_single_asset: bool) -> Option<String> {
        drag.drop_state.disabled_info = None;
        let (ok, info) = self.global_poll(drag, has_single_asset);
        if !ok { drag.drop_state.disabled_info = info.clone(); drag.drop_state.tooltip = info.unwrap_or_default(); return None; }
        for boxes in [region, area, window] {
            // Clone opname out to end the borrow before mutating drag further.
            let found = self.dropbox_active_in(boxes, drag).map(|d| d.opname.clone());
            if found.is_some() { return found; }
        }
        None
    }
    pub fn drop_update_active(&mut self, drag: &mut WmDrag, xy: [i32; 2], win_size: [i32; 2],
                              region: &[WmDropBox], area: &[WmDropBox], window: &[WmDropBox]) {
        if xy[0] < 0 || xy[1] < 0 || xy[0] > win_size[0] || xy[1] > win_size[1] { return; }
        drag.drop_state.has_ui_context = true;
        drag.drop_state.tooltip = String::new();
        let prev = drag.drop_state.active_dropbox.clone();
        let drop = self.dropbox_active(drag, region, area, window, false);
        if drop != prev {
            if let Some(p) = &prev { self.actions.push(DragAction::TimerRemove(p.clone()));
                self.actions.push(DragAction::OnExit(p.clone())); }
            if let Some(d) = &drop { self.actions.push(DragAction::OnEnter(d.clone())); }
            drag.drop_state.active_dropbox = drop;
        }
        if drag.drop_state.active_dropbox.is_none() { drag.drop_state.has_ui_context = false; }
    }
    pub fn drop_prepare(&mut self, drag: &WmDrag) {
        if let Some(op) = &drag.drop_state.active_dropbox { self.actions.push(DragAction::OperatorCall(op.clone())); }
    }
    pub fn drag_free(&mut self, drag: &WmDrag) {
        if let Some(op) = &drag.drop_state.active_dropbox { self.actions.push(DragAction::OnExit(op.clone())); }
        if drag.flags & WM_DRAG_FREE_DATA != 0 { self.actions.push(DragAction::FreeData(drag.drag_type)); }
    }
    pub fn drags_exit(&mut self, drags: &[WmDrag]) {
        for d in drags { self.drag_free(d); }
        self.actions.push(DragAction::TagRedraw);
    }
    pub fn draw_default(&mut self, drag: &WmDrag, xy: [i32; 2], preview_size: i32) {
        let _ = preview_size;
        self.actions.push(DragAction::DrawIcon { xy });
        let name = drag.get_item_name();
        if !name.is_empty() { self.actions.push(DragAction::DrawItemName { name, xy }); }
        if !drag.drop_state.tooltip.is_empty() {
            self.actions.push(DragAction::DrawTooltip { text: drag.drop_state.tooltip.clone(), xy });
        }
        if let Some(info) = &drag.drop_state.disabled_info {
            self.actions.push(DragAction::DrawRedAlert { text: info.clone(), xy });
        }
    }
}
pub fn preview_icon_size(ui_scale: f32) -> i32 { (96.0 * ui_scale) as i32 }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn path_accessors() { let d = WmDrag::data_create(0, WM_DRAG_PATH,
            DragPayload::Path(create_path_data(&["a.blend", "b.txt"])), WM_DRAG_NOP);
        assert_eq!(d.get_single_path(), Some("a.blend"));
        assert_eq!(d.get_single_path_typed(FILE_TYPE_TEXT), Some("b.txt"));
        assert!(d.has_path_file_type(FILE_TYPE_IMAGE | FILE_TYPE_TEXT));
        assert_eq!(d.get_item_name(), "Dragging 2 files"); }
    #[test] fn active_priority() { let sys = DragDropSystem::default();
        let mut drag = WmDrag::data_create(0, WM_DRAG_NAME, DragPayload::Name("x".into()), 0);
        let region = vec![WmDropBox { opname: "R_OT".into(), poll_ok: true, operator_poll_ok: true, operator_name: "Region Op".into(), ..Default::default() }];
        let window = vec![WmDropBox { opname: "W_OT".into(), poll_ok: true, operator_poll_ok: true, ..Default::default() }];
        assert_eq!(sys.dropbox_active(&mut drag, &region, &[], &window, false).as_deref(), Some("R_OT"));
        assert_eq!(drag.drop_state.tooltip, "Region Op"); }
    #[test] fn string_firstline() { let d = WmDrag::data_create(0, WM_DRAG_STRING, DragPayload::Text("a\nb".into()), 0);
        assert_eq!(d.get_string_firstline(), "a"); }
}

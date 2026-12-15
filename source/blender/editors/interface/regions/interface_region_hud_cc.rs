//! HUD (operator redo) floating region: region lookup by type+index hint,
//! redo poll, panel registration, layout sizing/clamping, ensure/clear
//! lifecycle over stand-in area/region types. Panel/operator execution and
//! drawing are recorded as actions.
pub const ORIGINAL_PATH: &str =
    "source/blender/editors/interface/regions/interface_region_hud.cc";
pub const ORIGINAL_LINES: u32 = 489;
pub const STATUS: &str = "written-partial: live panel layout/draw, operator redo poll/template, view2d/GPU drawing";

pub const RGN_TYPE_WINDOW: i16 = 0;
pub const RGN_TYPE_HUD: i16 = 13;
pub const RGN_ALIGN_FLOAT: i16 = 9;
pub const AREAMINX: i32 = 32;
pub const HEADERY: i32 = 26;
pub const NC_WM: u32 = 1;
pub const ND_HISTORY: u32 = 1 << 12;

pub mod rgn_flags {
    pub const HIDDEN: u32 = 1 << 0;
    pub const HIDDEN_BY_USER: u32 = 1 << 1;
    pub const TOO_SMALL: u32 = 1 << 2;
    pub const DYNAMIC_SIZE: u32 = 1 << 3;
    pub const TEMP_REGIONDATA: u32 = 1 << 4;
    pub const SIZE_CLAMP_X: u32 = 1 << 5;
    pub const SIZE_CLAMP_Y: u32 = 1 << 6;
}
pub mod area_flags {
    pub const REGION_SIZE_UPDATE: u32 = 1 << 0;
}
pub mod keymap_flags {
    pub const UI: u32 = 1 << 0;
    pub const VIEW2D: u32 = 1 << 1;
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RectI {
    pub xmin: i32,
    pub xmax: i32,
    pub ymin: i32,
    pub ymax: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HudRegionData {
    pub regionid: i16,
    /// Index among regions of `regionid`; falls back to first when stale
    /// (e.g. after leaving quad-view).
    pub region_index_hint: i32,
}
impl Default for HudRegionData {
    fn default() -> Self {
        Self { regionid: -1, region_index_hint: -1 }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Region {
    pub id: usize,
    pub regiontype: i16,
    pub alignment: i16,
    pub overlap: bool,
    pub flag: u32,
    pub winrct: RectI,
    pub winx: i32,
    pub winy: i32,
    pub sizex: i32,
    pub sizey: i32,
    pub visible: bool,
    pub offset: [f32; 2],
    pub minzoom: f32,
    pub maxzoom: f32,
    pub regiondata: Option<HudRegionData>,
    pub panel_count: usize,
    pub redraw_tagged: bool,
}
impl Region {
    pub fn new(id: usize, regiontype: i16) -> Self {
        Self {
            id,
            regiontype,
            alignment: 0,
            overlap: false,
            flag: 0,
            winrct: RectI::default(),
            winx: 0,
            winy: 0,
            sizex: 0,
            sizey: 0,
            visible: true,
            offset: [0.0, 0.0],
            minzoom: 0.0,
            maxzoom: 0.0,
            regiondata: None,
            panel_count: 0,
            redraw_tagged: false,
        }
    }
    pub fn hidden(&self) -> bool {
        self.flag & rgn_flags::HIDDEN != 0
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Area {
    pub space_type: i32,
    pub flag: u32,
    pub regions: Vec<Region>,
    pub redraw_tagged: bool,
    pub region_size_update_tagged: bool,
}
impl Area {
    pub fn find_region_type(&self, region_type: i16) -> Option<usize> {
        self.regions.iter().position(|r| r.regiontype == region_type)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum HudAction {
    PanelsInit,
    AddRegionHandlers,
    TagRedraw { region_id: usize },
    TagAreaRedraw,
    TagRegionSizeUpdate,
    PanelsLayout,
    PanelsDraw,
    DrawMenuBack { rect: RectI },
    ClearTransparent,
    FloatingInit,
    UpdateRegionSizes,
    SetContextRegion(Option<usize>),
    TemplateOperatorRedoProperties,
    DisableLayout,
    SetPanelDrawName(String),
}

/// Index of `region_id` among same-type regions; -1 when not found
/// (upstream asserts unreachable; -1 then selects the first match).
pub fn area_calc_region_type_index(area: &Area, region_id: usize) -> i32 {
    let Some(region) = area.regions.iter().find(|r| r.id == region_id) else {
        return -1;
    };
    let mut index = 0;
    for iter in &area.regions {
        if iter.regiontype != region.regiontype {
            continue;
        }
        if iter.id == region_id {
            return index;
        }
        index += 1;
    }
    -1
}

/// Find by type and index hint; negative hint or missing index falls back
/// to the first region of the type.
pub fn area_find_region_by_type_and_index_hint(
    area: &Area,
    region_type: i16,
    index_hint: i32,
) -> Option<usize> {
    let hint = index_hint.max(0);
    let mut first_match = None;
    let mut index = 0;
    for (pos, region) in area.regions.iter().enumerate() {
        if region.regiontype != region_type {
            continue;
        }
        if index == hint {
            return Some(pos);
        }
        if first_match.is_none() {
            first_match = Some(pos);
        }
        index += 1;
    }
    first_match
}

/// Inputs to the redo poll, supplied by the caller's operator system.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RedoPollInputs {
    pub has_last_redo: bool,
    pub repeat_check: bool,
    pub ui_poll: bool,
    pub operator_poll: bool,
}

/// `last_redo_poll`: poll the last redo operator in the context of the
/// region it was originally invoked from (restored afterwards).
pub fn last_redo_poll(
    area: &Area,
    region_type: i16,
    region_index_hint: i32,
    inputs: RedoPollInputs,
    actions: &mut Vec<HudAction>,
) -> bool {
    if !inputs.has_last_redo {
        return false;
    }
    let region_op = if region_type != -1 {
        area_find_region_by_type_and_index_hint(area, region_type, region_index_hint)
            .map(|pos| area.regions[pos].id)
    } else {
        None
    };
    actions.push(HudAction::SetContextRegion(region_op));
    let success = inputs.repeat_check && inputs.ui_poll && inputs.operator_poll;
    actions.push(HudAction::SetContextRegion(None));
    success
}

pub fn hud_region_hide(region: &mut Region) {
    region.flag |= rgn_flags::HIDDEN;
    // Zeroed rect avoids flagging a region-size update other regions
    // do not depend on.
    region.winrct = RectI::default();
}

pub fn hud_panel_operator_redo_poll(
    area: &Area,
    inputs: RedoPollInputs,
    actions: &mut Vec<HudAction>,
) -> bool {
    if let Some(pos) = area.find_region_type(RGN_TYPE_HUD) {
        if let Some(hrd) = area.regions[pos].regiondata {
            return last_redo_poll(area, hrd.regionid, hrd.region_index_hint, inputs, actions);
        }
    }
    false
}

pub fn hud_panel_operator_redo_draw_header(op_name: &str) -> Vec<HudAction> {
    vec![HudAction::SetPanelDrawName(op_name.to_string())]
}

/// Redo panel draw plan: disabled layout when the operator UI is not
/// enabled; persistent layout-panel states keyed by operator idname.
#[derive(Clone, Debug, PartialEq)]
pub struct RedoDrawPlan {
    pub actions: Vec<HudAction>,
    pub persistent_states_idname: String,
}
pub fn hud_panel_operator_redo_draw(
    has_op: bool,
    ui_enabled: bool,
    op_idname: &str,
) -> Option<RedoDrawPlan> {
    if !has_op {
        return None;
    }
    let mut actions = Vec::new();
    if !ui_enabled {
        actions.push(HudAction::DisableLayout);
    }
    actions.push(HudAction::TemplateOperatorRedoProperties);
    Some(RedoDrawPlan {
        actions,
        persistent_states_idname: op_idname.to_string(),
    })
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PanelTypeDef {
    pub idname: &'static str,
    pub label: &'static str,
    pub translation_context: &'static str,
    pub space_type: i32,
    pub region_type: i32,
    pub default_closed: bool,
    pub draw_header: &'static str,
    pub draw: &'static str,
    pub poll: &'static str,
}
pub fn hud_panels_register(space_type: i32, region_type: i32) -> PanelTypeDef {
    PanelTypeDef {
        idname: "OPERATOR_PT_redo",
        label: "Redo",
        translation_context: "default",
        space_type,
        region_type,
        default_closed: true,
        draw_header: "hud_panel_operator_redo_draw_header",
        draw: "hud_panel_operator_redo_draw",
        poll: "hud_panel_operator_redo_poll",
    }
}

pub fn hud_region_init(region: &mut Region) -> Vec<HudAction> {
    // No zoom for the redo panel.
    region.minzoom = 1.0;
    region.maxzoom = 1.0;
    region.flag |= rgn_flags::TEMP_REGIONDATA;
    vec![HudAction::PanelsInit, HudAction::AddRegionHandlers]
}

pub fn hud_region_free(region: &mut Region) {
    region.regiondata = None;
}

/// `hud_region_layout`: hide when there is nothing redoable; otherwise lay
/// out panels and resize the floating region (with optional clamping),
/// re-laying out after a resize to avoid hi-dpi glitches.
pub fn hud_region_layout(
    area_flag: u32,
    region: &mut Region,
    redo_ok: bool,
    ui_scale: f32,
    panel_size: [i32; 2],
) -> Vec<HudAction> {
    if region.regiondata.is_none() || !redo_ok {
        region.redraw_tagged = true;
        hud_region_hide(region);
        return vec![HudAction::TagRedraw { region_id: region.id }];
    }
    let size_y_before = region.sizey;
    region.sizex = panel_size[0];
    region.sizey = panel_size[1];
    let mut actions = vec![HudAction::PanelsLayout];
    if region.panel_count > 0
        && (area_flag & area_flags::REGION_SIZE_UPDATE != 0 || region.sizey != size_y_before)
    {
        let mut winx_new = (ui_scale * (region.sizex as f32 + 0.5)) as i32;
        let mut winy_new = (ui_scale * (region.sizey as f32 + 0.5)) as i32;
        if region.flag & rgn_flags::SIZE_CLAMP_X != 0 {
            winx_new = winx_new.min(region.winx);
        }
        if region.flag & rgn_flags::SIZE_CLAMP_Y != 0 {
            winy_new = winy_new.min(region.winy);
        }
        region.winx = winx_new;
        region.winy = winy_new;
        region.winrct.xmax = region.winrct.xmin + region.winx - 1;
        region.winrct.ymax = region.winrct.ymin + region.winy - 1;
        actions.push(HudAction::PanelsLayout);
    }
    actions
}

pub fn hud_region_draw(region: &Region) -> Vec<HudAction> {
    let mut actions = vec![HudAction::ClearTransparent];
    if !region.hidden() {
        actions.push(HudAction::DrawMenuBack {
            rect: RectI { xmin: 0, xmax: region.winx, ymin: 0, ymax: region.winy },
        });
        actions.push(HudAction::PanelsDraw);
    }
    actions
}

pub fn hud_region_listener(region: &mut Region, category: u32, data: u32) -> Vec<HudAction> {
    if category == NC_WM && data == ND_HISTORY {
        region.redraw_tagged = true;
        return vec![HudAction::TagRedraw { region_id: region.id }];
    }
    Vec::new()
}

#[derive(Clone, Debug, PartialEq)]
pub struct RegionTypeDef {
    pub regionid: i16,
    pub keymapflag: u32,
    pub listener: &'static str,
    pub layout: &'static str,
    pub draw: &'static str,
    pub init: &'static str,
    pub free: &'static str,
    pub prefsizex: i32,
    pub prefsizey: i32,
    pub lock_all_draw: bool,
    pub panels: Vec<PanelTypeDef>,
}

/// `ED_area_type_hud`: region-type definition table for the HUD.
pub fn ed_area_type_hud(space_type: i32) -> RegionTypeDef {
    RegionTypeDef {
        regionid: RGN_TYPE_HUD,
        keymapflag: keymap_flags::UI | keymap_flags::VIEW2D,
        listener: "hud_region_listener",
        layout: "hud_region_layout",
        draw: "hud_region_draw",
        init: "hud_region_init",
        free: "hud_region_free",
        // Preferred size avoids a false TOO_SMALL on first creation.
        prefsizex: AREAMINX,
        prefsizey: HEADERY,
        lock_all_draw: true,
        panels: vec![hud_panels_register(space_type, RGN_TYPE_HUD as i32)],
    }
}

/// Insert a HUD region before the window region (or append), floating.
pub fn hud_region_add(area: &mut Area, new_id: usize) -> usize {
    let mut region = Region::new(new_id, RGN_TYPE_HUD);
    region.alignment = RGN_ALIGN_FLOAT;
    region.overlap = true;
    region.flag |= rgn_flags::DYNAMIC_SIZE;
    if let Some(win_pos) = area.find_region_type(RGN_TYPE_WINDOW) {
        area.regions.insert(win_pos, region);
        win_pos
    } else {
        area.regions.push(region);
        area.regions.len() - 1
    }
}

/// Hide HUDs in every area except `area_keep` (index into `areas`).
pub fn ed_area_type_hud_clear(areas: &mut [Area], area_keep: Option<usize>) -> Vec<HudAction> {
    let mut actions = Vec::new();
    for (i, area) in areas.iter_mut().enumerate() {
        if Some(i) == area_keep {
            continue;
        }
        let mut hid_any = false;
        for region in &mut area.regions {
            if region.regiontype == RGN_TYPE_HUD && !region.hidden() {
                let id = region.id;
                hud_region_hide(region);
                region.redraw_tagged = true;
                actions.push(HudAction::TagRedraw { region_id: id });
                hid_any = true;
            }
        }
        if hid_any {
            area.redraw_tagged = true;
            actions.push(HudAction::TagAreaRedraw);
        }
    }
    actions
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HudEnsureInputs {
    pub has_region_type: bool,
    pub redo_ok: bool,
    /// Region the operator was invoked from: (type, id), never HUD itself.
    pub region_op: Option<(i16, usize)>,
    pub scroller_size: [f32; 2],
    pub ui_scale: f32,
    pub panel_size: [i32; 2],
}

/// `ED_area_type_hud_ensure` (single-area part; clearing other areas is
/// `ed_area_type_hud_clear`). Returns whether the HUD ends up visible.
pub fn ed_area_type_hud_ensure(
    area: &mut Area,
    inputs: HudEnsureInputs,
    next_region_id: usize,
) -> (bool, Vec<HudAction>) {
    let mut actions = Vec::new();
    if !inputs.has_region_type {
        return (false, actions);
    }
    if let Some(pos) = area.find_region_type(RGN_TYPE_HUD) {
        if area.regions[pos].flag & rgn_flags::HIDDEN_BY_USER != 0 {
            hud_region_hide(&mut area.regions[pos]);
            return (false, actions);
        }
    }
    let existing = area.find_region_type(RGN_TYPE_HUD);
    let was_hidden = existing.map_or(true, |pos| !area.regions[pos].visible);
    let region_index_hint = inputs
        .region_op
        .map(|(_, id)| area_calc_region_type_index(area, id))
        .unwrap_or(-1);
    if !inputs.redo_ok {
        if let Some(pos) = existing {
            area.regions[pos].redraw_tagged = true;
            let id = area.regions[pos].id;
            hud_region_hide(&mut area.regions[pos]);
            actions.push(HudAction::TagRedraw { region_id: id });
        }
        return (false, actions);
    }
    let init = existing.is_none();
    let pos = existing.unwrap_or_else(|| hud_region_add(area, next_region_id));
    if init {
        area.region_size_update_tagged = true;
        actions.push(HudAction::TagRegionSizeUpdate);
    } else {
        if area.regions[pos].hidden() {
            area.region_size_update_tagged = true;
            actions.push(HudAction::TagRegionSizeUpdate);
        }
        area.regions[pos].flag &= !rgn_flags::HIDDEN;
    }
    let hrd = area.regions[pos].regiondata.get_or_insert_with(HudRegionData::default);
    match inputs.region_op {
        Some((region_type, _)) => {
            hrd.regionid = region_type;
            hrd.region_index_hint = region_index_hint;
        }
        None => {
            hrd.regionid = -1;
            hrd.region_index_hint = -1;
        }
    }
    if init {
        actions.push(HudAction::UpdateRegionSizes);
    }
    actions.push(HudAction::FloatingInit);
    area.regions[pos].redraw_tagged = true;
    actions.push(HudAction::TagRedraw { region_id: area.regions[pos].id });
    if area.find_region_type(RGN_TYPE_WINDOW).is_some() {
        area.regions[pos].offset = inputs.scroller_size;
    }
    area.regions[pos].minzoom = 1.0;
    area.regions[pos].maxzoom = 1.0;
    area.regions[pos].visible = !area.regions[pos].hidden();
    if area.regions[pos].visible {
        let area_flag = area.flag;
        let mut layout_actions = hud_region_layout(
            area_flag,
            &mut area.regions[pos],
            true,
            inputs.ui_scale,
            inputs.panel_size,
        );
        actions.append(&mut layout_actions);
        let _ = was_hidden;
    }
    let region = &mut area.regions[pos];
    region.visible =
        region.flag & (rgn_flags::HIDDEN | rgn_flags::TOO_SMALL) == 0;
    (region.visible, actions)
}

/// Region the redo operator originally ran in, via stored hint.
pub fn ed_area_type_hud_redo_region_find(area: &Area, hud_pos: usize) -> Option<usize> {
    let hrd = area.regions.get(hud_pos)?.regiondata?;
    if hrd.regionid == -1 {
        return None;
    }
    area_find_region_by_type_and_index_hint(area, hrd.regionid, hrd.region_index_hint)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn area_with(types: &[i16]) -> Area {
        Area {
            regions: types.iter().enumerate().map(|(i, t)| Region::new(i, *t)).collect(),
            ..Default::default()
        }
    }
    #[test]
    fn index_and_hint_fallback() {
        let area = area_with(&[0, 5, 5, 5]);
        assert_eq!(area_calc_region_type_index(&area, 3), 2);
        assert_eq!(area_calc_region_type_index(&area, 99), -1);
        assert_eq!(area_find_region_by_type_and_index_hint(&area, 5, 1), Some(2));
        // Stale hint (quad-view exit) falls back to first of type.
        assert_eq!(area_find_region_by_type_and_index_hint(&area, 5, 9), Some(1));
        assert_eq!(area_find_region_by_type_and_index_hint(&area, 5, -1), Some(1));
        assert_eq!(area_find_region_by_type_and_index_hint(&area, 7, 0), None);
    }
    #[test]
    fn ensure_creates_before_window_and_shows() {
        let mut area = area_with(&[RGN_TYPE_WINDOW]);
        area.regions[0].panel_count = 0;
        let inputs = HudEnsureInputs {
            has_region_type: true,
            redo_ok: true,
            region_op: Some((RGN_TYPE_WINDOW, 0)),
            panel_size: [200, 100],
            ui_scale: 1.0,
            ..Default::default()
        };
        let (visible, _) = ed_area_type_hud_ensure(&mut area, inputs, 42);
        assert!(visible);
        assert_eq!(area.regions[0].regiontype, RGN_TYPE_HUD);
        assert_eq!(ed_area_type_hud_redo_region_find(&area, 0), Some(1));
    }
    #[test]
    fn ensure_respects_hidden_by_user_and_no_redo() {
        let mut area = area_with(&[RGN_TYPE_HUD, RGN_TYPE_WINDOW]);
        area.regions[0].flag |= rgn_flags::HIDDEN_BY_USER;
        let inputs = HudEnsureInputs { has_region_type: true, redo_ok: true, ..Default::default() };
        assert!(!ed_area_type_hud_ensure(&mut area, inputs, 9).0);
        assert!(area.regions[0].hidden());
    }
    #[test]
    fn layout_clamps_and_hides() {
        let mut region = Region::new(1, RGN_TYPE_HUD);
        region.regiondata = Some(HudRegionData::default());
        region.panel_count = 1;
        region.winx = 100;
        region.winy = 50;
        region.flag |= rgn_flags::SIZE_CLAMP_X | rgn_flags::SIZE_CLAMP_Y;
        hud_region_layout(area_flags::REGION_SIZE_UPDATE, &mut region, true, 2.0, [200, 100]);
        assert_eq!((region.winx, region.winy), (100, 50));
        hud_region_layout(0, &mut region, false, 1.0, [10, 10]);
        assert!(region.hidden());
        assert_eq!(region.winrct, RectI::default());
    }
    #[test]
    fn clear_keeps_one_area() {
        let mut areas = vec![area_with(&[RGN_TYPE_HUD]), area_with(&[RGN_TYPE_HUD])];
        ed_area_type_hud_clear(&mut areas, Some(0));
        assert!(!areas[0].regions[0].hidden());
        assert!(areas[1].regions[0].hidden());
    }
}

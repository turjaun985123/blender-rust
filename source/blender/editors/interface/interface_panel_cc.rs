//! Panel management: instanced panels, expansion state, search
//! filtering, alignment/animation, drag-collapse, category tabs and
//! panel event handling.
//!
//! Panels, panel types and regions are stand-ins carrying the fields
//! the logic reads. Drawing (backdrop, border, title, category tabs)
//! is reduced to draw plans; panel-type poll/draw callbacks and the
//! window-manager handlers/timers are recorded as actions. The
//! ordering, sizing, expansion and state-machine logic follows
//! upstream.

pub const ORIGINAL_PATH: &str = "source/blender/editors/interface/interface_panel.cc";
pub const ORIGINAL_LINES: u32 = 3035;
pub const STATUS: &str =
    "written-partial: GPU panel/tab drawing, panel-type poll/draw callbacks, WM handlers and animation timers";

/// Panel animation duration / timer interval in seconds.
pub const ANIMATION_TIME: f64 = 0.30;
pub const ANIMATION_INTERVAL: f64 = 0.02;
/// Fallback category for old scripts (`PNL_CATEGORY_FALLBACK`).
pub const CATEGORY_FALLBACK: &str = "Misc";

/// Panel flag bits (`ePanel_Flag`).
pub mod panel_flag {
    pub const SELECT: u32 = 1 << 0;
    pub const CLOSED: u32 = 1 << 2;
    pub const PIN: u32 = 1 << 5;
    pub const POPOVER: u32 = 1 << 6;
    pub const INSTANCED_LIST_ORDER_CHANGED: u32 = 1 << 7;
}

/// Panel runtime flag bits (`PanelRuntimeFlag`).
pub mod panel_runtime_flag {
    pub const LAST_ADDED: u32 = 1 << 0;
    pub const ACTIVE: u32 = 1 << 2;
    pub const WAS_ACTIVE: u32 = 1 << 3;
    pub const ANIM_ALIGN: u32 = 1 << 4;
    pub const NEW_ADDED: u32 = 1 << 5;
    pub const SEARCH_FILTER_MATCH: u32 = 1 << 7;
    pub const USE_CLOSED_FROM_SEARCH: u32 = 1 << 8;
    pub const WAS_CLOSED: u32 = 1 << 9;
    pub const IS_DRAG_DROP: u32 = 1 << 10;
    pub const ACTIVE_BORDER: u32 = 1 << 11;
}

/// Panel type flag bits.
pub mod panel_type_flag {
    pub const DEFAULT_CLOSED: u32 = 1 << 0;
    pub const NO_HEADER: u32 = 1 << 1;
    pub const HIDE_HEADER: u32 = 1 << 2;
    pub const INSTANCED: u32 = 1 << 3;
    pub const HEADER_LAYOUT_EXPAND: u32 = 1 << 4;
}

/// Mouse position relative to a panel (`PanelMouseState`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PanelMouseState {
    Outside,
    InsideContent,
    InsideHeader,
    InsideLayoutPanelHeader,
}

/// Active panel interaction state (`HandlePanelState`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HandlePanelState {
    Drag,
    Animation,
    Exit,
}

/// Runtime data for an active panel interaction (`HandlePanelData`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HandlePanelData {
    pub state: HandlePanelState,
    pub starttime: f64,
    pub startx: i32,
    pub starty: i32,
    pub startofsx: i32,
    pub startofsy: i32,
    pub start_cur_xmin: f32,
    pub start_cur_ymin: f32,
}

/// Panel type stand-in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PanelType {
    pub idname: String,
    pub label: String,
    pub category: String,
    pub context: String,
    pub flag: u32,
    /// Parent panel type idname, for sub-panels.
    pub parent: Option<String>,
    /// Child panel type idnames, in registration order.
    pub children: Vec<String>,
    /// Poll result stand-in (context poll callback).
    pub poll: bool,
}

impl PanelType {
    pub fn new(idname: &str, label: &str) -> Self {
        Self {
            idname: idname.to_string(),
            label: label.to_string(),
            category: String::new(),
            context: String::new(),
            flag: 0,
            parent: None,
            children: Vec::new(),
            poll: true,
        }
    }

    pub fn default_closed(&self) -> bool {
        self.flag & panel_type_flag::DEFAULT_CLOSED != 0
    }
    pub fn no_header(&self) -> bool {
        self.flag & panel_type_flag::NO_HEADER != 0
    }
    pub fn is_instanced(&self) -> bool {
        self.flag & panel_type_flag::INSTANCED != 0
    }
}

/// Panel stand-in.
#[derive(Debug, Clone, PartialEq)]
pub struct Panel {
    pub type_idname: String,
    pub panelname: String,
    pub drawname: Option<String>,
    pub ofsx: i32,
    pub ofsy: i32,
    /// Size including children.
    pub sizex: i32,
    pub sizey: i32,
    /// Size excluding children (own block).
    pub blocksizex: i32,
    pub blocksizey: i32,
    pub labelofs: i32,
    pub flag: u32,
    pub runtime_flag: u32,
    pub sortorder: i32,
    pub children: Vec<Panel>,
    /// Custom data identity for instanced panels.
    pub custom_data_id: Option<u64>,
    /// Whether custom data is currently active (drawn).
    pub custom_data_active: bool,
    /// Pin-to-last custom flag.
    pub pin_to_last: bool,
    pub activedata: Option<HandlePanelData>,
    /// Search-filter match of this panel's own content.
    pub search_match: bool,
    /// Context pointers set on the panel.
    pub context_pointers: Vec<(String, u64)>,
}

impl Panel {
    pub fn new(panel_type: &PanelType) -> Self {
        let mut panel = Self {
            type_idname: panel_type.idname.clone(),
            panelname: panel_type.idname.clone(),
            drawname: None,
            ofsx: 0,
            ofsy: 0,
            sizex: 0,
            sizey: 0,
            blocksizex: 0,
            blocksizey: 0,
            labelofs: 0,
            flag: 0,
            runtime_flag: 0,
            sortorder: 0,
            children: Vec::new(),
            custom_data_id: None,
            custom_data_active: false,
            pin_to_last: false,
            activedata: None,
            search_match: false,
            context_pointers: Vec::new(),
        };
        if panel_type.default_closed() {
            panel.flag |= panel_flag::CLOSED;
        }
        panel
    }

    pub fn is_closed_flag(&self) -> bool {
        self.flag & panel_flag::CLOSED != 0
    }
    pub fn is_pinned(&self) -> bool {
        self.flag & panel_flag::PIN != 0
    }
    pub fn is_active(&self) -> bool {
        self.runtime_flag & panel_runtime_flag::ACTIVE != 0
    }
    pub fn is_dragging(&self) -> bool {
        self.runtime_flag & panel_runtime_flag::IS_DRAG_DROP != 0
    }
}

/// `panel_is_closed`: during property search, the search-filter
/// status decides instead of the closed flag.
pub fn panel_is_closed(panel: &Panel) -> bool {
    if panel.runtime_flag & panel_runtime_flag::USE_CLOSED_FROM_SEARCH != 0 {
        return panel.runtime_flag & panel_runtime_flag::SEARCH_FILTER_MATCH == 0;
    }
    panel.is_closed_flag()
}

/// `panel_is_active`.
pub fn panel_is_active(panel: &Panel) -> bool {
    panel.is_active()
}

/// `panel_can_be_pinned`: only panels with a header in a region that
/// shows categories can be pinned (stand-in rule: header + category).
pub fn panel_can_be_pinned(panel_type: &PanelType) -> bool {
    !panel_type.no_header() && !panel_type.category.is_empty()
}

/* ------------------------------------------------------------------ */
/* Instanced panels                                                    */

/// `panel_add_instanced`: create a panel (and its children) for an
/// instanced panel type, appended with the next sort order.
pub fn panel_add_instanced(
    panels: &mut Vec<Panel>,
    panel_type: &PanelType,
    all_types: &[PanelType],
    custom_data_id: Option<u64>,
) -> usize {
    let mut panel = Panel::new(panel_type);
    panel.custom_data_id = custom_data_id;
    panel.runtime_flag |= panel_runtime_flag::NEW_ADDED;
    for child_idname in &panel_type.children {
        if let Some(child_type) = all_types.iter().find(|t| &t.idname == child_idname) {
            panel_add_instanced(&mut panel.children, child_type, all_types, custom_data_id);
        }
    }
    let max_sortorder = panels.iter().map(|p| p.sortorder).max().unwrap_or(0);
    panel.sortorder = max_sortorder + 1;
    panels.push(panel);
    panels.len() - 1
}

/// `list_panel_unique_str`: unique name for a list panel, from its
/// type and custom data.
pub fn list_panel_unique_str(panel: &Panel) -> String {
    match panel.custom_data_id {
        Some(id) => format!("{}:{}", panel.type_idname, id),
        None => panel.type_idname.clone(),
    }
}

/// `panel_delete`: remove a panel (and children) from a list.
pub fn panel_delete(panels: &mut Vec<Panel>, index: usize) -> Option<Panel> {
    if index < panels.len() {
        Some(panels.remove(index))
    } else {
        None
    }
}

/// `panels_free_instanced`: drop every instanced panel, recording an
/// exit-state action per removed panel.
pub fn panels_free_instanced(
    panels: &mut Vec<Panel>,
    all_types: &[PanelType],
) -> Vec<PanelAction> {
    let mut actions = Vec::new();
    panels.retain(|panel| {
        let instanced = all_types
            .iter()
            .find(|t| t.idname == panel.type_idname)
            .is_some_and(|t| t.is_instanced());
        if instanced {
            actions.push(PanelAction::ExitState(panel.panelname.clone()));
        }
        !instanced
    });
    actions
}

/// `panel_list_matches_data`: does the panel list already match the
/// given instanced data ids, in order?
pub fn panel_list_matches_data(
    panels: &[Panel],
    panel_type: &PanelType,
    data_ids: &[u64],
) -> bool {
    let instanced: Vec<&Panel> = panels
        .iter()
        .filter(|panel| panel.type_idname == panel_type.idname)
        .collect();
    instanced.len() == data_ids.len()
        && instanced
            .iter()
            .zip(data_ids)
            .all(|(panel, id)| panel.custom_data_id == Some(*id))
}

/// `reorder_instanced_panel_list`: rebuild the instanced panels of a
/// type in the order of `data_ids`, reusing existing panels (keeping
/// their expansion state) and creating/removing as needed. Non-
/// instanced panels keep their relative position at the front.
pub fn reorder_instanced_panel_list(
    panels: &mut Vec<Panel>,
    panel_type: &PanelType,
    all_types: &[PanelType],
    data_ids: &[u64],
) {
    let mut others: Vec<Panel> = Vec::new();
    let mut existing: Vec<Panel> = Vec::new();
    for panel in panels.drain(..) {
        if panel.type_idname == panel_type.idname {
            existing.push(panel);
        } else {
            others.push(panel);
        }
    }
    let mut reordered = others;
    for id in data_ids {
        if let Some(position) = existing
            .iter()
            .position(|panel| panel.custom_data_id == Some(*id))
        {
            reordered.push(existing.remove(position));
        } else {
            let mut scratch = Vec::new();
            panel_add_instanced(&mut scratch, panel_type, all_types, Some(*id));
            reordered.extend(scratch);
        }
    }
    // Renumber sort orders to match display order.
    for (index, panel) in reordered.iter_mut().enumerate() {
        panel.sortorder = index as i32;
    }
    *panels = reordered;
}

/* ------------------------------------------------------------------ */
/* Expansion state from list data                                      */

/// Expansion flags stored per list item (`uiPanelDataExpansion`):
/// one bit per (sub-)panel, in traversal order.
pub const MAX_EXPANSION_FLAGS: usize = 16;

fn set_expand_recursive(panel: &mut Panel, flags: u32, flag_index: &mut usize) {
    if *flag_index < MAX_EXPANSION_FLAGS {
        let expanded = flags & (1 << *flag_index) != 0;
        if expanded {
            panel.flag &= !panel_flag::CLOSED;
        } else {
            panel.flag |= panel_flag::CLOSED;
        }
        *flag_index += 1;
    }
    for child in &mut panel.children {
        set_expand_recursive(child, flags, flag_index);
    }
}

/// `panel_set_expansion_from_list_data`: apply stored expansion bits.
pub fn panel_set_expansion_from_list_data(panel: &mut Panel, flags: u32) {
    let mut flag_index = 0;
    set_expand_recursive(panel, flags, &mut flag_index);
}

fn get_expand_recursive(panel: &Panel, flags: &mut u32, flag_index: &mut usize) {
    if *flag_index < MAX_EXPANSION_FLAGS {
        if !panel.is_closed_flag() {
            *flags |= 1 << *flag_index;
        }
        *flag_index += 1;
    }
    for child in &panel.children {
        get_expand_recursive(child, flags, flag_index);
    }
}

/// `get_panel_expand_flag` / `set_panels_list_data_expand_flag`:
/// collect expansion bits for storing back into list data.
pub fn panel_get_expansion_flags(panel: &Panel) -> u32 {
    let mut flags = 0;
    let mut flag_index = 0;
    get_expand_recursive(panel, &mut flags, &mut flag_index);
    flags
}

/// `panel_set_flag_recursive` / `panel_set_runtime_flag_recursive`.
pub fn panel_set_flag_recursive(panel: &mut Panel, flag: u32, value: bool) {
    if value {
        panel.flag |= flag;
    } else {
        panel.flag &= !flag;
    }
    for child in &mut panel.children {
        panel_set_flag_recursive(child, flag, value);
    }
}

pub fn panel_set_runtime_flag_recursive(panel: &mut Panel, flag: u32, value: bool) {
    if value {
        panel.runtime_flag |= flag;
    } else {
        panel.runtime_flag &= !flag;
    }
    for child in &mut panel.children {
        panel_set_runtime_flag_recursive(child, flag, value);
    }
}

/// `panels_collapse_all`: close every panel except the one the
/// action came from (and its ancestors are the caller's concern).
pub fn panels_collapse_all(panels: &mut [Panel], except_panelname: Option<&str>) {
    for panel in panels {
        if Some(panel.panelname.as_str()) != except_panelname {
            panel.flag |= panel_flag::CLOSED;
        }
        panels_collapse_all(&mut panel.children, except_panelname);
    }
}

/* ------------------------------------------------------------------ */
/* Panel lookup, begin/end, sizing                                     */

/// `panel_find_by_type`.
pub fn panel_find_by_type<'a>(panels: &'a [Panel], type_idname: &str) -> Option<&'a Panel> {
    panels.iter().find(|panel| panel.type_idname == type_idname)
}

/// `panel_type_context_poll`: type poll plus context match (empty
/// context matches everything).
pub fn panel_type_context_poll(panel_type: &PanelType, context: &str) -> bool {
    panel_type.poll && (panel_type.context.is_empty() || panel_type.context == context)
}

/// `panel_begin`: find or create the panel for a type in a region,
/// marking it active for this layout pass. Returns its index.
pub fn panel_begin(panels: &mut Vec<Panel>, panel_type: &PanelType) -> usize {
    if let Some(index) = panels
        .iter()
        .position(|panel| panel.type_idname == panel_type.idname && panel.custom_data_id.is_none())
    {
        panels[index].runtime_flag |= panel_runtime_flag::ACTIVE;
        return index;
    }
    let mut panel = Panel::new(panel_type);
    panel.runtime_flag |= panel_runtime_flag::ACTIVE | panel_runtime_flag::NEW_ADDED;
    let max_sortorder = panels.iter().map(|p| p.sortorder).max().unwrap_or(0);
    panel.sortorder = max_sortorder + 1;
    panels.push(panel);
    panels.len() - 1
}

/// `panel_end`: record the drawn size.
pub fn panel_end(panel: &mut Panel, width: i32, height: i32) {
    panel.blocksizex = width;
    panel.blocksizey = height;
    panel.sizex = width;
    panel.sizey = panel_size_y(panel);
}

/// `panel_drawname_set`.
pub fn panel_drawname_set(panel: &mut Panel, name: &str) {
    panel.drawname = Some(name.to_string());
}

/// Header height used in size calculations (`PNL_HEADER` stand-in,
/// one unit).
pub const PANEL_HEADER_HEIGHT: i32 = 20;

/// `get_panel_size_y`: content height, or just the header when
/// closed. Panels without a header contribute only content.
pub fn get_panel_size_y(panel: &Panel, panel_type: &PanelType) -> i32 {
    if panel_is_closed(panel) {
        if panel_type.no_header() {
            0
        } else {
            PANEL_HEADER_HEIGHT
        }
    } else {
        panel.blocksizey
    }
}

/// `get_panel_real_size_y`: size including children.
pub fn get_panel_real_size_y(panel: &Panel) -> i32 {
    let children: i32 = panel.children.iter().map(get_panel_real_size_y).sum();
    if panel_is_closed(panel) {
        PANEL_HEADER_HEIGHT
    } else {
        panel.blocksizey + children
    }
}

/// `panel_size_y`.
pub fn panel_size_y(panel: &Panel) -> i32 {
    get_panel_real_size_y(panel)
}

/// `panel_calculate_size_recursive`: recompute sizex/sizey bottom-up.
pub fn panel_calculate_size_recursive(panel: &mut Panel) {
    for child in &mut panel.children {
        panel_calculate_size_recursive(child);
    }
    panel.sizex = panel
        .children
        .iter()
        .map(|child| child.sizex)
        .max()
        .unwrap_or(0)
        .max(panel.blocksizex);
    panel.sizey = get_panel_real_size_y(panel);
}

/// `panel_label_offset`: label indent from the block.
pub fn panel_label_offset(panel: &Panel) -> (i32, i32) {
    (panel.labelofs, 0)
}

/* ------------------------------------------------------------------ */
/* Search filter                                                       */

/// `panel_tag_search_filter_match` + recursive match test: a panel
/// matches when its own content or any child matches.
pub fn panel_matches_search_filter(panel: &Panel) -> bool {
    panel.search_match || panel.children.iter().any(panel_matches_search_filter)
}

fn set_search_expansion_recursive(panel: &mut Panel) {
    let matches = panel_matches_search_filter(panel);
    if matches {
        panel.runtime_flag |= panel_runtime_flag::SEARCH_FILTER_MATCH;
    } else {
        panel.runtime_flag &= !panel_runtime_flag::SEARCH_FILTER_MATCH;
    }
    panel.runtime_flag |= panel_runtime_flag::USE_CLOSED_FROM_SEARCH;
    for child in &mut panel.children {
        set_search_expansion_recursive(child);
    }
}

/// `region_panels_set_expansion_from_search_filter`: while searching,
/// matching panels (and their parents) are expanded, others closed.
pub fn region_panels_set_expansion_from_search_filter(panels: &mut [Panel]) {
    for panel in panels {
        set_search_expansion_recursive(panel);
    }
}

/// Clear search-driven expansion, returning to stored closed flags.
pub fn region_panels_clear_search_filter(panels: &mut [Panel]) {
    for panel in panels {
        panel.runtime_flag &=
            !(panel_runtime_flag::USE_CLOSED_FROM_SEARCH | panel_runtime_flag::SEARCH_FILTER_MATCH);
        region_panels_clear_search_filter(&mut panel.children);
    }
}

/// `panel_remove_invisible_layouts_recursive`: panels that are not
/// active (not drawn this pass) lose their layout; returns names of
/// panels whose layouts were removed.
pub fn panel_remove_invisible_layouts(panels: &mut [Panel]) -> Vec<String> {
    let mut removed = Vec::new();
    for panel in panels {
        if !panel.is_active() {
            removed.push(panel.panelname.clone());
            panel.blocksizex = 0;
            panel.blocksizey = 0;
        }
        removed.extend(panel_remove_invisible_layouts(&mut panel.children));
    }
    removed
}

/* ------------------------------------------------------------------ */
/* Realignment and animation                                           */

/// Result of the realign check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RealignCheck {
    pub needs_realign: bool,
    /// Panel to animate, if any.
    pub panel_animation: Option<String>,
}

/// `panel_active_animation_changed` (recursive): detect active-flag
/// or expansion changes; report the panel to animate and whether
/// animation is suppressed by another interaction.
fn active_animation_changed(
    panels: &[Panel],
    all_types: &[PanelType],
    panel_animation: &mut Option<String>,
    no_animation: &mut bool,
) -> bool {
    for panel in panels {
        let has_parent = all_types
            .iter()
            .find(|t| t.idname == panel.type_idname)
            .is_some_and(|t| t.parent.is_some());
        if !has_parent {
            let was_active = panel.runtime_flag & panel_runtime_flag::WAS_ACTIVE != 0;
            if was_active != panel.is_active() {
                return true;
            }
        }
        let was_closed = panel.runtime_flag & panel_runtime_flag::WAS_CLOSED != 0;
        if was_closed != panel_is_closed(panel) {
            *panel_animation = Some(panel.panelname.clone());
            return false;
        }
        if panel.is_active() && !panel_is_closed(panel) {
            if active_animation_changed(&panel.children, all_types, panel_animation, no_animation)
            {
                return true;
            }
        }
        if let Some(data) = &panel.activedata {
            if data.state == HandlePanelState::Animation {
                *panel_animation = Some(panel.panelname.clone());
            } else {
                *no_animation = true;
            }
        }
        if panel.runtime_flag & panel_runtime_flag::ANIM_ALIGN != 0 && panel_animation.is_none() {
            *panel_animation = Some(panel.panelname.clone());
        }
    }
    false
}

/// `panels_need_realign`: properties tab switch, panel add/remove, or
/// an expansion change that should animate.
pub fn panels_need_realign(
    panels: &[Panel],
    all_types: &[PanelType],
    properties_tab_switched: bool,
) -> RealignCheck {
    if properties_tab_switched {
        return RealignCheck {
            needs_realign: true,
            panel_animation: None,
        };
    }
    let mut panel_animation = None;
    let mut no_animation = false;
    if active_animation_changed(panels, all_types, &mut panel_animation, &mut no_animation) {
        return RealignCheck {
            needs_realign: true,
            panel_animation: None,
        };
    }
    if panel_animation.is_some() {
        return RealignCheck {
            needs_realign: true,
            panel_animation: if no_animation { None } else { panel_animation },
        };
    }
    RealignCheck {
        needs_realign: false,
        panel_animation: None,
    }
}

/// One panel's aligned position (`PanelSort`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PanelSort {
    pub panelname: String,
    pub new_offset_x: i32,
    pub new_offset_y: i32,
}

/// `compare_panel` ordering: pinned panels first, then sort order.
/// (Pinned panels stick to the top of the region.)
pub fn compare_panel(a: &Panel, b: &Panel) -> std::cmp::Ordering {
    b.is_pinned()
        .cmp(&a.is_pinned())
        .then_with(|| a.sortorder.cmp(&b.sortorder))
}

/// `align_sub_panels` + `uiAlignPanelStep` core: compute aligned
/// offsets for the visible panels of a region, stacking them
/// vertically from `start_y`. Closed panels take header height;
/// inactive panels are skipped. `factor` interpolates between the
/// current offset and the aligned offset during animation
/// (1.0 = fully aligned).
pub fn align_panels_step(
    panels: &[Panel],
    all_types: &[PanelType],
    start_y: i32,
    factor: f32,
) -> Vec<PanelSort> {
    let mut visible: Vec<&Panel> = panels.iter().filter(|panel| panel.is_active()).collect();
    visible.sort_by(|a, b| compare_panel(a, b));
    let mut y = start_y;
    let mut result = Vec::new();
    for panel in visible {
        let panel_type = all_types.iter().find(|t| t.idname == panel.type_idname);
        let height = match panel_type {
            Some(panel_type) => get_panel_size_y(panel, panel_type),
            None => panel.sizey,
        };
        let target_y = y;
        let animated_y = panel.ofsy + ((target_y - panel.ofsy) as f32 * factor) as i32;
        result.push(PanelSort {
            panelname: panel.panelname.clone(),
            new_offset_x: panel.ofsx,
            new_offset_y: animated_y,
        });
        y += height;
    }
    result
}

/// `panels_size`: total width/height of the aligned panel stack.
pub fn panels_size(panels: &[Panel], all_types: &[PanelType]) -> (i32, i32) {
    let mut width = 0;
    let mut height = 0;
    for panel in panels.iter().filter(|panel| panel.is_active()) {
        width = width.max(panel.sizex);
        if let Some(panel_type) = all_types.iter().find(|t| t.idname == panel.type_idname) {
            height += get_panel_size_y(panel, panel_type);
        }
    }
    (width, height)
}

/// `do_animate`: animation progress for a panel expanding/collapsing
/// or aligning, as a 0..1 factor from elapsed time.
pub fn animation_factor(starttime: f64, now: f64) -> f32 {
    if ANIMATION_TIME <= 0.0 {
        return 1.0;
    }
    ((now - starttime) / ANIMATION_TIME).clamp(0.0, 1.0) as f32
}

/// `panels_begin`: clear per-pass flags before layout.
pub fn panels_begin(panels: &mut [Panel]) {
    for panel in panels {
        if panel.is_active() {
            panel.runtime_flag |= panel_runtime_flag::WAS_ACTIVE;
        } else {
            panel.runtime_flag &= !panel_runtime_flag::WAS_ACTIVE;
        }
        if panel_is_closed(panel) {
            panel.runtime_flag |= panel_runtime_flag::WAS_CLOSED;
        } else {
            panel.runtime_flag &= !panel_runtime_flag::WAS_CLOSED;
        }
        panel.runtime_flag &= !panel_runtime_flag::ACTIVE;
        panels_begin(&mut panel.children);
    }
}

/* ------------------------------------------------------------------ */
/* Categories                                                          */

/// One panel category tab.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PanelCategory {
    pub idname: String,
    pub icon: i32,
}

/// Region category state.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PanelCategories {
    pub categories: Vec<PanelCategory>,
    /// Active category idname per stack entry (last is current).
    pub active_stack: Vec<String>,
}

impl PanelCategories {
    /// `panel_category_add` (deduplicated).
    pub fn add(&mut self, name: &str, icon: i32) {
        if !self.categories.iter().any(|cat| cat.idname == name) {
            self.categories.push(PanelCategory {
                idname: name.to_string(),
                icon,
            });
        }
    }

    /// `panel_category_clear_all`.
    pub fn clear_all(&mut self) {
        self.categories.clear();
        self.active_stack.clear();
    }

    /// `panel_category_find` / `panel_category_index_find`.
    pub fn find(&self, idname: &str) -> Option<&PanelCategory> {
        self.categories.iter().find(|cat| cat.idname == idname)
    }

    pub fn index_find(&self, idname: &str) -> Option<usize> {
        self.categories.iter().position(|cat| cat.idname == idname)
    }

    /// `panel_category_active_set`: push/activate a category, with
    /// fallback to the first category when it does not exist.
    pub fn active_set(&mut self, idname: &str, fallback: bool) {
        if self.find(idname).is_some() {
            self.active_stack.retain(|name| name != idname);
            self.active_stack.push(idname.to_string());
        } else if fallback {
            if let Some(first) = self.categories.first() {
                let first = first.idname.clone();
                self.active_set(&first, false);
            }
        }
    }

    /// `panel_category_index_active_set`.
    pub fn index_active_set(&mut self, index: usize) {
        if let Some(category) = self.categories.get(index) {
            let idname = category.idname.clone();
            self.active_set(&idname, false);
        }
    }

    /// `panel_category_active_set_default`: only when nothing active.
    pub fn active_set_default(&mut self, idname: &str) {
        if self.active_stack.is_empty() {
            self.active_set(idname, true);
        }
    }

    /// `panel_category_active_get`: current category, optionally
    /// setting a fallback first.
    pub fn active_get(&mut self, set_fallback: bool) -> Option<String> {
        if self.active_stack.is_empty() && set_fallback {
            if let Some(first) = self.categories.first() {
                let first = first.idname.clone();
                self.active_set(&first, false);
            }
        }
        self.active_stack.last().cloned()
    }

    /// `panel_category_is_visible` / tabs visibility: tabs show when
    /// there is more than one category.
    pub fn tabs_visible(&self) -> bool {
        self.categories.len() > 1
    }

    /// `handle_panel_category_cycling`: Ctrl+Tab style cycling by
    /// `direction` (+1/-1), wrapping around.
    pub fn cycle(&mut self, direction: i32) -> Option<String> {
        if self.categories.is_empty() {
            return None;
        }
        let current = self
            .active_stack
            .last()
            .and_then(|name| self.index_find(name))
            .unwrap_or(0) as i32;
        let len = self.categories.len() as i32;
        let next = (current + direction).rem_euclid(len) as usize;
        self.index_active_set(next);
        self.active_stack.last().cloned()
    }
}

/// `panel_category_show_tab`: activate a category (recorded action
/// plus state change).
pub fn panel_category_show_tab(
    categories: &mut PanelCategories,
    category: &str,
) -> Vec<PanelAction> {
    categories.active_set(category, true);
    vec![PanelAction::ShowCategoryTab(category.to_string())]
}

/// Draw plan for the category tab bar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CategoryTabsPlan {
    pub tabs: Vec<(String, bool)>, // (idname, is_active)
    pub active_index: Option<usize>,
}

/// `panel_category_tabs_draw_all` plan.
pub fn panel_category_tabs_plan(categories: &PanelCategories) -> CategoryTabsPlan {
    let active = categories.active_stack.last();
    CategoryTabsPlan {
        tabs: categories
            .categories
            .iter()
            .map(|cat| (cat.idname.clone(), Some(&cat.idname) == active))
            .collect(),
        active_index: active.and_then(|name| categories.index_find(name)),
    }
}

/// `panel_region_width_set`: region width from aspect and unscaled
/// size (category tabs add their width when visible).
pub fn panel_region_width(aspect: f32, unscaled_size: i32, tabs_visible: bool, tab_width: i32) -> i32 {
    let base = (unscaled_size as f32 * aspect) as i32;
    if tabs_visible {
        base + tab_width
    } else {
        base
    }
}

/// `region_panels_fits_only_categories`: region too narrow for
/// anything but the tab bar.
pub fn region_panels_fits_only_categories(region_width: i32, tab_width: i32) -> bool {
    region_width <= tab_width
}

/// `panel_region_visible_width_ensure`: widen to at least the tab
/// bar plus a minimum content width. Returns the new width and
/// whether it changed.
pub fn panel_region_visible_width_ensure(
    region_width: i32,
    tab_width: i32,
    min_content_width: i32,
) -> (i32, bool) {
    let needed = tab_width + min_content_width;
    if region_width < needed {
        (needed, true)
    } else {
        (region_width, false)
    }
}

/* ------------------------------------------------------------------ */
/* Drawing decisions                                                   */

/// `panel_should_show_background`: background shows for panels with
/// a header in regions that draw panel backgrounds, and always for
/// popovers.
pub fn panel_should_show_background(
    panel: &Panel,
    panel_type: &PanelType,
    region_draws_background: bool,
) -> bool {
    if panel.flag & panel_flag::POPOVER != 0 {
        return true;
    }
    region_draws_background && !panel_type.no_header()
}

/// Title color choice for a panel header.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PanelTitleColor {
    Normal,
    Active,
    SearchMatch,
}

/// `panel_title_color_get` decision.
pub fn panel_title_color(panel: &Panel) -> PanelTitleColor {
    if panel.runtime_flag & panel_runtime_flag::SEARCH_FILTER_MATCH != 0
        && panel.runtime_flag & panel_runtime_flag::USE_CLOSED_FROM_SEARCH != 0
    {
        PanelTitleColor::SearchMatch
    } else if panel.runtime_flag & panel_runtime_flag::ACTIVE_BORDER != 0 {
        PanelTitleColor::Active
    } else {
        PanelTitleColor::Normal
    }
}

/// Draw plan for one panel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PanelDrawPlan {
    pub panelname: String,
    pub show_background: bool,
    pub show_border: bool,
    pub show_shadow: bool,
    pub title_color: PanelTitleColor,
    pub header_height: i32,
    pub closed: bool,
}

/// `panels_draw` / `draw_aligned_panel` plan for one panel.
pub fn panel_draw_plan(
    panel: &Panel,
    panel_type: &PanelType,
    region_draws_background: bool,
) -> PanelDrawPlan {
    PanelDrawPlan {
        panelname: panel.panelname.clone(),
        show_background: panel_should_show_background(panel, panel_type, region_draws_background),
        show_border: panel.runtime_flag & panel_runtime_flag::ACTIVE_BORDER != 0,
        show_shadow: panel.flag & panel_flag::POPOVER != 0,
        title_color: panel_title_color(panel),
        header_height: if panel_type.no_header() {
            0
        } else {
            PANEL_HEADER_HEIGHT
        },
        closed: panel_is_closed(panel),
    }
}

/* ------------------------------------------------------------------ */
/* Event handling                                                      */

/// Recorded panel side effects.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PanelAction {
    ExitState(String),
    ShowCategoryTab(String),
    StartAnimation(String),
    StopAnimation(String),
    TagRedraw,
    SetActiveCategory(String),
}

/// `panel_mouse_state_get`: classify the mouse position. `y` is
/// measured from the panel top; the header occupies the first
/// `header_height` pixels.
pub fn panel_mouse_state(
    panel: &Panel,
    mouse_x: i32,
    mouse_y_from_top: i32,
    header_height: i32,
    over_layout_panel_header: bool,
) -> PanelMouseState {
    if mouse_x < panel.ofsx || mouse_x > panel.ofsx + panel.sizex || mouse_y_from_top < 0 {
        return PanelMouseState::Outside;
    }
    if mouse_y_from_top < header_height {
        if over_layout_panel_header {
            PanelMouseState::InsideLayoutPanelHeader
        } else {
            PanelMouseState::InsideHeader
        }
    } else if mouse_y_from_top <= panel.sizey {
        PanelMouseState::InsideContent
    } else {
        PanelMouseState::Outside
    }
}

/// `handle_panel_header` click logic: clicking the header toggles
/// expansion (Ctrl collapses all others); clicking the pin area
/// toggles pinning. Returns recorded actions.
pub fn handle_panel_header_click(
    panels: &mut [Panel],
    panelname: &str,
    ctrl: bool,
    on_pin_area: bool,
) -> Vec<PanelAction> {
    let mut actions = Vec::new();
    if on_pin_area {
        for panel in panels.iter_mut() {
            if panel.panelname == panelname {
                panel.flag ^= panel_flag::PIN;
            }
        }
        actions.push(PanelAction::TagRedraw);
        return actions;
    }
    if ctrl {
        panels_collapse_all(panels, Some(panelname));
    }
    for panel in panels.iter_mut() {
        if panel.panelname == panelname {
            panel.flag ^= panel_flag::CLOSED;
            panel.activedata = Some(HandlePanelData {
                state: HandlePanelState::Animation,
                starttime: 0.0,
                startx: 0,
                starty: 0,
                startofsx: panel.ofsx,
                startofsy: panel.ofsy,
                start_cur_xmin: 0.0,
                start_cur_ymin: 0.0,
            });
            actions.push(PanelAction::StartAnimation(panelname.to_string()));
        }
    }
    actions.push(PanelAction::TagRedraw);
    actions
}

/// `layout_panel_toggle_open`: toggle a layout panel's open state.
pub fn layout_panel_toggle_open(panel: &mut Panel) -> bool {
    panel.flag ^= panel_flag::CLOSED;
    !panel.is_closed_flag()
}

/// Drag-collapse handler state (`PanelDragCollapseHandle`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PanelDragCollapseHandle {
    /// Whether panels were open when the drag started; dragging
    /// across headers sets them to the opposite state.
    pub was_open: bool,
    pub active: bool,
}

impl PanelDragCollapseHandle {
    /// `panel_drag_collapse_handler_add`.
    pub fn new(was_open: bool) -> Self {
        Self {
            was_open,
            active: true,
        }
    }

    /// `panel_drag_collapse`: hovering a header during the drag sets
    /// that panel to the target state (closed if it was open at drag
    /// start, open otherwise). Returns whether it changed.
    pub fn drag_over(&self, panel: &mut Panel) -> bool {
        if !self.active {
            return false;
        }
        let target_closed = self.was_open;
        if panel.is_closed_flag() != target_closed {
            if target_closed {
                panel.flag |= panel_flag::CLOSED;
            } else {
                panel.flag &= !panel_flag::CLOSED;
            }
            true
        } else {
            false
        }
    }

    /// `panel_drag_collapse_handler_remove`.
    pub fn remove(&mut self) {
        self.active = false;
    }
}

/// `panel_activate_state`: enter drag/animation/exit state.
pub fn panel_activate_state(panel: &mut Panel, state: HandlePanelState, now: f64) -> PanelAction {
    panel.activedata = Some(HandlePanelData {
        state,
        starttime: now,
        startx: 0,
        starty: 0,
        startofsx: panel.ofsx,
        startofsy: panel.ofsy,
        start_cur_xmin: 0.0,
        start_cur_ymin: 0.0,
    });
    if state == HandlePanelState::Drag {
        panel.runtime_flag |= panel_runtime_flag::IS_DRAG_DROP;
        panel_set_runtime_flag_recursive(panel, panel_runtime_flag::IS_DRAG_DROP, true);
    }
    PanelAction::StartAnimation(panel.panelname.clone())
}

/// `panel_stop_animation`.
pub fn panel_stop_animation(panel: &mut Panel) -> PanelAction {
    panel.activedata = None;
    panel.runtime_flag &= !panel_runtime_flag::IS_DRAG_DROP;
    PanelAction::StopAnimation(panel.panelname.clone())
}

/// `do_drag`: panel offset while dragging from the grab point.
pub fn panel_drag_offset(data: &HandlePanelData, mouse_x: i32, mouse_y: i32) -> (i32, i32) {
    (
        data.startofsx + (mouse_x - data.startx),
        data.startofsy + (mouse_y - data.starty),
    )
}

/// `handler_panel_region` decision summary: what a region-level
/// event does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegionPanelEvent {
    None,
    CycleCategory(i32),
    ShowCategory(usize),
    DragCollapse,
}

/// Classify a region panel event from its modifiers/position.
pub fn handler_panel_region_decision(
    ctrl_tab: bool,
    shift: bool,
    over_category_tab: Option<usize>,
    drag_collapse_active: bool,
) -> RegionPanelEvent {
    if ctrl_tab {
        RegionPanelEvent::CycleCategory(if shift { -1 } else { 1 })
    } else if let Some(index) = over_category_tab {
        RegionPanelEvent::ShowCategory(index)
    } else if drag_collapse_active {
        RegionPanelEvent::DragCollapse
    } else {
        RegionPanelEvent::None
    }
}

/* ------------------------------------------------------------------ */
/* Custom data and context pointers                                    */

/// `panel_custom_pin_to_last_get/set`, `panel_custom_data_active_*`.
pub fn panel_custom_pin_to_last_get(panel: &Panel) -> bool {
    panel.pin_to_last
}

pub fn panel_custom_pin_to_last_set(panel: &mut Panel, value: bool) {
    panel.pin_to_last = value;
}

pub fn panel_custom_data_active_get(panel: &Panel) -> bool {
    panel.custom_data_active
}

pub fn panel_custom_data_active_set(panel: &mut Panel) {
    panel.custom_data_active = true;
    for child in &mut panel.children {
        panel_custom_data_active_set(child);
    }
}

/// `panel_context_pointer_set`: set/replace a named context pointer.
pub fn panel_context_pointer_set(panel: &mut Panel, name: &str, pointer_id: u64) {
    if let Some(entry) = panel
        .context_pointers
        .iter_mut()
        .find(|(entry_name, _)| entry_name == name)
    {
        entry.1 = pointer_id;
    } else {
        panel.context_pointers.push((name.to_string(), pointer_id));
    }
}

/// `panel_custom_data_set`: assign custom data recursively.
pub fn panel_custom_data_set(panel: &mut Panel, custom_data_id: Option<u64>) {
    panel.custom_data_id = custom_data_id;
    for child in &mut panel.children {
        panel_custom_data_set(child, custom_data_id);
    }
}

/// `region_panels_sort_for_search_filter_visibility_change`: panels
/// matching the search filter sort before non-matching ones, keeping
/// relative order otherwise.
pub fn sort_panels_for_search_visibility(panels: &mut [Panel]) {
    panels.sort_by_key(|panel| !panel_matches_search_filter(panel));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn panel_type(idname: &str) -> PanelType {
        PanelType::new(idname, idname)
    }

    fn active_panel(panel_type: &PanelType, sortorder: i32, height: i32) -> Panel {
        let mut panel = Panel::new(panel_type);
        panel.runtime_flag |= panel_runtime_flag::ACTIVE;
        panel.sortorder = sortorder;
        panel.blocksizey = height;
        panel.sizex = 200;
        panel.sizey = height;
        panel
    }

    #[test]
    fn instanced_panels_get_children_and_sortorder() {
        let mut parent = panel_type("PARENT");
        parent.flag |= panel_type_flag::INSTANCED;
        parent.children = vec!["CHILD".into()];
        let child = panel_type("CHILD");
        let types = vec![parent.clone(), child];
        let mut panels = Vec::new();
        panel_add_instanced(&mut panels, &parent, &types, Some(1));
        panel_add_instanced(&mut panels, &parent, &types, Some(2));
        assert_eq!(panels.len(), 2);
        assert_eq!(panels[0].sortorder, 1);
        assert_eq!(panels[1].sortorder, 2);
        assert_eq!(panels[0].children.len(), 1);
        assert_eq!(panels[0].children[0].custom_data_id, Some(1));
        assert!(panels[0].runtime_flag & panel_runtime_flag::NEW_ADDED != 0);
        assert_eq!(list_panel_unique_str(&panels[0]), "PARENT:1");
        assert!(panel_list_matches_data(&panels, &parent, &[1, 2]));
        assert!(!panel_list_matches_data(&panels, &parent, &[2, 1]));
    }

    #[test]
    fn reorder_instanced_reuses_panels_and_state() {
        let mut parent = panel_type("ITEM");
        parent.flag |= panel_type_flag::INSTANCED;
        let types = vec![parent.clone()];
        let mut panels = Vec::new();
        panel_add_instanced(&mut panels, &parent, &types, Some(1));
        panel_add_instanced(&mut panels, &parent, &types, Some(2));
        panels[0].flag |= panel_flag::CLOSED;
        reorder_instanced_panel_list(&mut panels, &parent, &types, &[2, 3, 1]);
        let ids: Vec<Option<u64>> = panels.iter().map(|p| p.custom_data_id).collect();
        assert_eq!(ids, vec![Some(2), Some(3), Some(1)]);
        // The reused panel for id 1 kept its closed state.
        assert!(panels[2].is_closed_flag());
        assert_eq!(panels[2].sortorder, 2);
    }

    #[test]
    fn expansion_flags_round_trip() {
        let parent_type = panel_type("P");
        let child_type = panel_type("C");
        let mut panel = Panel::new(&parent_type);
        panel.children.push(Panel::new(&child_type));
        panel.children.push(Panel::new(&child_type));
        panel.children[0].flag |= panel_flag::CLOSED;
        let flags = panel_get_expansion_flags(&panel);
        assert_eq!(flags, 0b101);
        let mut restored = Panel::new(&parent_type);
        restored.children.push(Panel::new(&child_type));
        restored.children.push(Panel::new(&child_type));
        panel_set_expansion_from_list_data(&mut restored, flags);
        assert!(!restored.is_closed_flag());
        assert!(restored.children[0].is_closed_flag());
        assert!(!restored.children[1].is_closed_flag());
    }

    #[test]
    fn search_filter_expansion() {
        let panel_type = panel_type("P");
        let mut matching = Panel::new(&panel_type);
        matching.panelname = "matching".into();
        matching.search_match = true;
        matching.flag |= panel_flag::CLOSED;
        let mut other = Panel::new(&panel_type);
        other.panelname = "other".into();
        let mut panels = vec![matching, other];
        region_panels_set_expansion_from_search_filter(&mut panels);
        assert!(!panel_is_closed(&panels[0])); // expanded by search
        assert!(panel_is_closed(&panels[1])); // closed by search
        region_panels_clear_search_filter(&mut panels);
        assert!(panel_is_closed(&panels[0])); // stored flag again
        assert!(!panel_is_closed(&panels[1]));
    }

    #[test]
    fn align_panels_stacks_and_pins_first() {
        let type_a = panel_type("A");
        let type_b = panel_type("B");
        let type_c = panel_type("C");
        let types = vec![type_a.clone(), type_b.clone(), type_c.clone()];
        let mut a = active_panel(&type_a, 0, 100);
        a.panelname = "A".into();
        let mut b = active_panel(&type_b, 1, 50);
        b.panelname = "B".into();
        b.flag |= panel_flag::CLOSED; // header height only
        let mut c = active_panel(&type_c, 2, 80);
        c.panelname = "C".into();
        c.flag |= panel_flag::PIN;
        let panels = vec![a, b, c];
        let aligned = align_panels_step(&panels, &types, 0, 1.0);
        let names: Vec<&str> = aligned.iter().map(|s| s.panelname.as_str()).collect();
        assert_eq!(names, vec!["C", "A", "B"]); // pinned first
        assert_eq!(aligned[0].new_offset_y, 0);
        assert_eq!(aligned[1].new_offset_y, 80);
        assert_eq!(aligned[2].new_offset_y, 180);
        assert_eq!(panels_size(&panels, &types), (200, 80 + 100 + PANEL_HEADER_HEIGHT));
    }

    #[test]
    fn realign_detection() {
        let panel_type = panel_type("A");
        let types = vec![panel_type.clone()];
        let mut panel = active_panel(&panel_type, 0, 100);
        panel.runtime_flag |= panel_runtime_flag::WAS_ACTIVE;
        // No change: no realign.
        let check = panels_need_realign(&[panel.clone()], &types, false);
        assert!(!check.needs_realign);
        // Expansion changed: realign with animation.
        panel.flag |= panel_flag::CLOSED;
        let check = panels_need_realign(&[panel.clone()], &types, false);
        assert!(check.needs_realign);
        assert_eq!(check.panel_animation.as_deref(), Some("A"));
        // Properties tab switch always realigns.
        let check = panels_need_realign(&[panel], &types, true);
        assert!(check.needs_realign);
        assert_eq!(check.panel_animation, None);
    }

    #[test]
    fn categories_lifecycle_and_cycling() {
        let mut categories = PanelCategories::default();
        categories.add("Tool", 1);
        categories.add("Item", 2);
        categories.add("Tool", 1); // duplicate ignored
        assert_eq!(categories.categories.len(), 2);
        assert!(categories.tabs_visible());
        categories.active_set_default("Item");
        assert_eq!(categories.active_get(false).as_deref(), Some("Item"));
        categories.active_set_default("Tool"); // already active: no-op
        assert_eq!(categories.active_get(false).as_deref(), Some("Item"));
        assert_eq!(categories.cycle(1).as_deref(), Some("Tool"));
        assert_eq!(categories.cycle(-1).as_deref(), Some("Item"));
        // Unknown category with fallback goes to the first.
        categories.active_set("Nope", true);
        assert_eq!(categories.active_get(false).as_deref(), Some("Tool"));
        let plan = panel_category_tabs_plan(&categories);
        assert_eq!(plan.active_index, Some(0));
        categories.clear_all();
        assert!(categories.categories.is_empty());
        assert_eq!(categories.active_get(true), None);
    }

    #[test]
    fn header_click_toggles_and_ctrl_collapses_others() {
        let panel_type = panel_type("A");
        let mut panels = vec![
            active_panel(&panel_type, 0, 100),
            active_panel(&panel_type, 1, 100),
        ];
        panels[0].panelname = "one".into();
        panels[1].panelname = "two".into();
        let actions = handle_panel_header_click(&mut panels, "one", true, false);
        assert!(panels[0].is_closed_flag()); // toggled closed
        assert!(panels[1].is_closed_flag()); // collapsed by Ctrl
        assert!(actions
            .iter()
            .any(|action| matches!(action, PanelAction::StartAnimation(name) if name == "one")));
        // Pin area toggles pin instead.
        handle_panel_header_click(&mut panels, "two", false, true);
        assert!(panels[1].is_pinned());
        assert!(panels[1].is_closed_flag());
    }

    #[test]
    fn drag_collapse_sets_target_state() {
        let panel_type = panel_type("A");
        let mut panel = Panel::new(&panel_type);
        let mut handle = PanelDragCollapseHandle::new(true); // was open
        assert!(handle.drag_over(&mut panel));
        assert!(panel.is_closed_flag());
        assert!(!handle.drag_over(&mut panel)); // already target
        handle.remove();
        panel.flag &= !panel_flag::CLOSED;
        assert!(!handle.drag_over(&mut panel)); // inactive
    }

    #[test]
    fn mouse_state_and_draw_plan() {
        let mut panel_type = panel_type("A");
        panel_type.category = "Tool".into();
        let mut panel = active_panel(&panel_type, 0, 100);
        panel.ofsx = 10;
        assert_eq!(
            panel_mouse_state(&panel, 5, 5, PANEL_HEADER_HEIGHT, false),
            PanelMouseState::Outside
        );
        assert_eq!(
            panel_mouse_state(&panel, 50, 5, PANEL_HEADER_HEIGHT, false),
            PanelMouseState::InsideHeader
        );
        assert_eq!(
            panel_mouse_state(&panel, 50, 50, PANEL_HEADER_HEIGHT, false),
            PanelMouseState::InsideContent
        );
        assert!(panel_can_be_pinned(&panel_type));
        let plan = panel_draw_plan(&panel, &panel_type, true);
        assert!(plan.show_background);
        assert!(!plan.closed);
        panel_type.flag |= panel_type_flag::NO_HEADER;
        assert!(!panel_draw_plan(&panel, &panel_type, true).show_background);
    }
}

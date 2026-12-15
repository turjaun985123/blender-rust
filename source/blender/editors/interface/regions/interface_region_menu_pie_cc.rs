//! Pie-menu region: radial menu construction, click/hold style locking,
//! title sizing, level (overflow) menus and invoke planning over stand-ins.
//! Actual block/layout creation and modal handling are recorded as actions.
pub const ORIGINAL_PATH: &str =
    "source/blender/editors/interface/regions/interface_region_menu_pie.cc";
pub const ORIGINAL_LINES: u32 = 308;
pub const STATUS: &str = "written-partial: live block/layout creation, menu-type poll/draw callbacks, window event state";

pub const PIE_MAX_ITEMS: usize = 8;
pub const UI_UNIT_Y: i32 = 20;
pub const PIE_LAYOUT_WIDTH: i32 = 200;
pub const EVENT_NONE: i32 = 0;

pub mod pie_flags {
    pub const CLICK_STYLE: u32 = 1 << 0;
    pub const INITIAL_DIRECTION: u32 = 1 << 1;
}
pub mod block_flags {
    pub const PIE_MENU: u32 = 1 << 0;
    pub const POPUP_MEMORY: u32 = 1 << 1;
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BoundsType {
    #[default]
    None,
    PieCenter,
    PopupCenter,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PieMenuData {
    pub flags: u32,
    pub event_type: i32,
    pub title: String,
    pub icon: i32,
    pub pie_center_spawned: [i32; 2],
    pub direction: Option<f32>,
    pub alpha: f32,
}
impl PieMenuData {
    pub fn click_style(&self) -> bool {
        self.flags & pie_flags::CLICK_STYLE != 0
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct TitleButton {
    pub text: String,
    pub icon: i32,
    pub width: i32,
    pub height: i32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Block {
    pub name: String,
    pub flag: u32,
    pub bounds_type: BoundsType,
    pub puphash: u32,
    pub pie_data: Option<PieMenuData>,
    pub layout_width: i32,
    pub title_button: Option<TitleButton>,
    pub item_count: usize,
}

/// Stand-in window pie-event bookkeeping (`pie_event_type_last/lock`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WindowPieState {
    pub event_type_last: i32,
    pub event_type_lock: i32,
    pub mouse: [i32; 2],
}

#[derive(Clone, Debug, PartialEq)]
pub enum PieAction {
    CreateBlock { name: String },
    SetBoundsPieCenter { center: [i32; 2] },
    CreateLayout { width: i32 },
    AddTitleButton { text: String, icon: i32, width: i32 },
    LockEventType(i32),
    UnlockEventType,
    DrawMenuType(String),
    PollMenuType(String),
    EndBlock,
    ReportMissingMenu(String),
}

#[derive(Clone, Debug, PartialEq)]
pub struct PieMenu {
    pub pie_block: Block,
    pub mx: i32,
    pub my: i32,
    pub title: String,
    pub icon: i32,
    pub actions: Vec<PieAction>,
}

/// Deterministic string hash standing in for `popup_menu_hash`
/// (menu-memory key); FNV-1a over the title bytes.
pub fn popup_menu_hash(title: &str) -> u32 {
    let mut h: u32 = 0x811c_9dc5;
    for b in title.bytes() {
        h ^= b as u32;
        h = h.wrapping_mul(0x0100_0193);
    }
    h
}

/// Width of the centered pie title: text width plus icon slot when present.
pub fn pie_menu_title_width(name: &str, icon: i32, char_width: f32) -> i32 {
    let text_w = (name.chars().count() as f32 * char_width).ceil() as i32;
    let icon_w = if icon != 0 { UI_UNIT_Y } else { 0 };
    (text_w + icon_w).max(UI_UNIT_Y)
}

/// Decide click-style vs hold-style and the locked event type, mirroring
/// `pie_menu_begin`: no event means click style; a repeat of the last pie
/// key with no lock also degrades to click style reusing that event;
/// otherwise the press event is locked so releasing it confirms.
pub fn resolve_pie_style(event_type: Option<i32>, win: &mut WindowPieState) -> (bool, i32) {
    match event_type {
        None => {
            win.event_type_lock = EVENT_NONE;
            (true, EVENT_NONE)
        }
        Some(ev) => {
            if win.event_type_last != EVENT_NONE && win.event_type_lock == EVENT_NONE {
                (true, win.event_type_last)
            } else {
                win.event_type_lock = ev;
                (false, ev)
            }
        }
    }
}

/// `pie_menu_begin`: build the radial block, spawn center, title button.
pub fn pie_menu_begin(
    title: &str,
    icon: i32,
    event_type: Option<i32>,
    win: &mut WindowPieState,
    char_width: f32,
) -> PieMenu {
    let mut actions = vec![PieAction::CreateBlock {
        name: "pie_menu_begin".into(),
    }];
    let (click_style, locked_event) = resolve_pie_style(event_type, win);
    actions.push(if click_style {
        PieAction::UnlockEventType
    } else {
        PieAction::LockEventType(locked_event)
    });
    let mut data = PieMenuData {
        event_type: locked_event,
        title: title.to_string(),
        icon,
        pie_center_spawned: win.mouse,
        alpha: 1.0,
        ..Default::default()
    };
    if click_style {
        data.flags |= pie_flags::CLICK_STYLE;
    }
    let title_w = pie_menu_title_width(title, icon, char_width);
    actions.push(PieAction::CreateLayout {
        width: PIE_LAYOUT_WIDTH,
    });
    let has_title = !title.is_empty() || icon != 0;
    if has_title {
        actions.push(PieAction::AddTitleButton {
            text: title.to_string(),
            icon,
            width: title_w,
        });
    }
    actions.push(PieAction::SetBoundsPieCenter { center: win.mouse });
    PieMenu {
        pie_block: Block {
            name: "pie_menu_begin".into(),
            flag: block_flags::PIE_MENU,
            bounds_type: BoundsType::PieCenter,
            puphash: popup_menu_hash(title),
            pie_data: Some(data),
            layout_width: PIE_LAYOUT_WIDTH,
            title_button: has_title.then(|| TitleButton {
                text: title.to_string(),
                icon,
                width: title_w,
                height: UI_UNIT_Y,
            }),
            item_count: 0,
        },
        mx: win.mouse[0],
        my: win.mouse[1],
        title: title.to_string(),
        icon,
        actions,
    }
}

/// `block_func_PIE`: (re)create block contents around the spawn center.
pub fn block_func_pie(pie: &PieMenu) -> Block {
    let mut block = pie.pie_block.clone();
    block.bounds_type = BoundsType::PieCenter;
    if let Some(data) = &mut block.pie_data {
        data.pie_center_spawned = [pie.mx, pie.my];
    }
    block
}

pub fn pie_menu_end(pie: &mut PieMenu) {
    pie.actions.push(PieAction::EndBlock);
}

/// Layout handle; items beyond the radial capacity spill to a level menu.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PieLayout {
    pub items: Vec<String>,
    pub overflow: Vec<String>,
}
impl PieLayout {
    pub fn add(&mut self, label: impl Into<String>) {
        if self.items.len() < PIE_MAX_ITEMS {
            self.items.push(label.into());
        } else {
            self.overflow.push(label.into());
        }
    }
    pub fn needs_level(&self) -> bool {
        !self.overflow.is_empty()
    }
}
pub fn pie_menu_layout(_pie: &PieMenu) -> PieLayout {
    PieLayout::default()
}

/// Sector index for a mouse offset from the pie center. Sector 0 is
/// centered on -x (west); sectors sweep clockwise in screen space.
/// Returns `None` inside the dead zone or with no items.
pub fn pie_sector(offset: [f32; 2], item_count: usize, dead_zone: f32) -> Option<usize> {
    if item_count == 0 {
        return None;
    }
    if (offset[0] * offset[0] + offset[1] * offset[1]).sqrt() < dead_zone {
        return None;
    }
    let mut angle = std::f32::consts::PI - offset[1].atan2(offset[0]);
    if angle < 0.0 {
        angle += std::f32::consts::TAU;
    }
    let step = std::f32::consts::TAU / item_count as f32;
    Some(((angle + step * 0.5) / step).floor() as usize % item_count)
}

/// Unit direction of a sector center (inverse of `pie_sector`).
pub fn pie_sector_direction(idx: usize, item_count: usize) -> [f32; 2] {
    if item_count == 0 {
        return [0.0, 0.0];
    }
    let step = std::f32::consts::TAU / item_count as f32;
    let angle = std::f32::consts::PI - step * idx as f32;
    [angle.cos(), angle.sin()]
}

/// Item button centers around `center` at `radius`, in sector order.
pub fn pie_item_centers(center: [f32; 2], radius: f32, item_count: usize) -> Vec<[f32; 2]> {
    (0..item_count)
        .map(|i| {
            let d = pie_sector_direction(i, item_count);
            [center[0] + d[0] * radius, center[1] + d[1] * radius]
        })
        .collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperatorStatus {
    Finished,
    Cancelled,
    PassThrough,
}

/// `pie_menu_invoke`: menu must exist and poll before begin/draw/end.
pub fn pie_menu_invoke(
    idname: &str,
    menu_exists: bool,
    poll_ok: bool,
    title: &str,
    icon: i32,
    event_type: Option<i32>,
    win: &mut WindowPieState,
) -> (OperatorStatus, Option<PieMenu>) {
    if !menu_exists || !poll_ok {
        return (OperatorStatus::Cancelled, None);
    }
    let mut pie = pie_menu_begin(title, icon, event_type, win, 7.0);
    pie.actions.insert(0, PieAction::PollMenuType(idname.into()));
    pie.actions.push(PieAction::DrawMenuType(idname.into()));
    pie_menu_end(&mut pie);
    (OperatorStatus::Finished, Some(pie))
}

/// Overflow ("level") data behind one extra sector of the parent pie.
#[derive(Clone, Debug, PartialEq)]
pub struct PieMenuLevelData {
    pub title: String,
    pub icon: i32,
    pub remaining: Vec<String>,
}
impl PieMenuLevelData {
    pub fn is_empty(&self) -> bool {
        self.remaining.is_empty()
    }
}

/// `pie_menu_level_create`: at most `PIE_MAX_ITEMS - 1` direct items plus
/// one level sector; the rest go to the level. No level when all fit.
pub fn pie_menu_level_create(
    title: &str,
    icon: i32,
    items: Vec<String>,
) -> (Vec<String>, Option<PieMenuLevelData>) {
    if items.len() <= PIE_MAX_ITEMS {
        return (items, None);
    }
    let (parent, rest) = items.split_at(PIE_MAX_ITEMS - 1);
    let mut parent = parent.to_vec();
    parent.push("More...".to_string());
    (
        parent,
        Some(PieMenuLevelData {
            title: title.to_string(),
            icon,
            remaining: rest.to_vec(),
        }),
    )
}

/// `pie_menu_level_invoke`: open the level pie at the current mouse pos.
pub fn pie_menu_level_invoke(level: &PieMenuLevelData, win: &mut WindowPieState) -> PieMenu {
    let mut pie = pie_menu_begin(&level.title, level.icon, None, win, 7.0);
    pie.pie_block.item_count = level.remaining.len().min(PIE_MAX_ITEMS);
    pie_menu_end(&mut pie);
    pie
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn title_width_icon() {
        assert!(pie_menu_title_width("View", 3, 7.0) > pie_menu_title_width("View", 0, 7.0));
        assert_eq!(pie_menu_title_width("", 0, 7.0), UI_UNIT_Y);
    }
    #[test]
    fn click_vs_hold() {
        let mut win = WindowPieState { mouse: [10, 20], ..Default::default() };
        let pie = pie_menu_begin("T", 0, None, &mut win, 7.0);
        assert!(pie.pie_block.pie_data.as_ref().unwrap().click_style());
        assert_eq!(pie.mx, 10);
        let mut win2 = WindowPieState::default();
        let pie2 = pie_menu_begin("T", 0, Some(42), &mut win2, 7.0);
        assert!(!pie2.pie_block.pie_data.as_ref().unwrap().click_style());
        assert_eq!(win2.event_type_lock, 42);
    }
    #[test]
    fn level_split() {
        let items: Vec<String> = (0..12).map(|i| i.to_string()).collect();
        let (parent, level) = pie_menu_level_create("T", 0, items);
        assert_eq!(parent.len(), PIE_MAX_ITEMS);
        assert_eq!(level.unwrap().remaining.len(), 5);
        let (p2, l2) = pie_menu_level_create("T", 0, vec!["a".into()]);
        assert_eq!(p2.len(), 1);
        assert!(l2.is_none());
    }
    #[test]
    fn sector_round_trip() {
        assert_eq!(pie_sector([1.0, 0.0], 8, 10.0), None);
        assert_eq!(pie_sector([-100.0, 0.0], 8, 10.0), Some(0));
        for i in 0..8 {
            let d = pie_sector_direction(i, 8);
            assert_eq!(pie_sector([d[0] * 100.0, d[1] * 100.0], 8, 10.0), Some(i));
        }
        assert_eq!(pie_item_centers([0.0, 0.0], 50.0, 4).len(), 4);
    }
    #[test]
    fn invoke_missing() {
        let mut win = WindowPieState::default();
        assert_eq!(
            pie_menu_invoke("X", false, true, "T", 0, None, &mut win).0,
            OperatorStatus::Cancelled
        );
    }
}

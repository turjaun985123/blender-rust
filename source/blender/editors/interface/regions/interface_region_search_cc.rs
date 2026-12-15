//! Search-box region: item collection, selection/scroll state, sizing,
//! event handling and layout geometry over stand-in button/region types.
pub const ORIGINAL_PATH: &str =
    "source/blender/editors/interface/regions/interface_region_search.cc";
pub const ORIGINAL_LINES: u32 = 1269;
pub const STATUS: &str =
    "written-partial: GPU drawing of items/previews, WM tooltip timer, font measurement";

pub const SEARCH_ITEMS: usize = 10;
pub const UI_UNIT_X: i32 = 20;
pub const UI_UNIT_Y: i32 = 20;
pub const UI_ICON_SIZE: i32 = 16;
pub const UI_SEARCHBOX_TRIA_H: i32 = 10;
pub const UI_POPUP_MARGIN: i32 = 10;
pub const UI_SEP_CHAR: char = '\u{1f}';
pub const ICON_NONE: i32 = 0;
pub const BUT_DISABLED: i64 = 1 << 0;
pub const BUT_INACTIVE: i64 = 1 << 1;
pub const BUT_REDALERT: i64 = 1 << 2;
pub const BUT_HAS_SEP_CHAR: i64 = 1 << 3;
pub const BUT_VALUE_CLEAR: i64 = 1 << 4;
const ALLOWED_ITEM_FLAGS: i64 = BUT_DISABLED | BUT_INACTIVE | BUT_REDALERT | BUT_HAS_SEP_CHAR;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RectI {
    pub xmin: i32,
    pub xmax: i32,
    pub ymin: i32,
    pub ymax: i32,
}
impl RectI {
    pub fn size_x(&self) -> i32 {
        self.xmax - self.xmin
    }
    pub fn size_y(&self) -> i32 {
        self.ymax - self.ymin
    }
    pub fn contains(&self, x: i32, y: i32) -> bool {
        x >= self.xmin && x < self.xmax && y >= self.ymin && y < self.ymax
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct SearchItem {
    pub name: String,
    pub pointer: usize,
    pub icon: i32,
    pub but_flag: i64,
    pub name_prefix_offset: u8,
}
impl SearchItem {
    pub fn display_name(&self) -> &str {
        let off = (self.name_prefix_offset as usize).min(self.name.len());
        &self.name[off..]
    }
}

/// Mirrors `SearchItems`: bounded window over a longer result list.
/// `offset` is scroll offset, `offset_i` the skip counter while filling.
#[derive(Clone, Debug)]
pub struct SearchItems {
    pub maxitem: usize,
    pub maxstrlen: usize,
    pub offset: i32,
    pub offset_i: i32,
    pub more: bool,
    pub items: Vec<SearchItem>,
    pub has_icon: bool,
    /// Autocomplete hijack: names collected here instead of items.
    pub autocpl: Option<Vec<String>>,
    /// Active-item hijack: counting/position-finding pass.
    pub active: Option<usize>,
    /// Count during the active-item pass (items stay empty).
    pub counted: usize,
}
impl Default for SearchItems {
    fn default() -> Self {
        Self {
            maxitem: SEARCH_ITEMS,
            maxstrlen: 256,
            offset: 0,
            offset_i: 0,
            more: false,
            items: Vec::new(),
            has_icon: false,
            autocpl: None,
            active: None,
            counted: 0,
        }
    }
}
impl SearchItems {
    pub fn totitem(&self) -> usize {
        if self.active.is_some() {
            self.counted
        } else {
            self.items.len()
        }
    }
    pub fn clear(&mut self) {
        self.items.clear();
        self.counted = 0;
        self.more = false;
        self.has_icon = false;
    }
}

/// `search_item_add`; false when window full (`more` set): stop adding.
pub fn search_item_add(
    items: &mut SearchItems,
    name: &str,
    pointer: usize,
    iconid: i32,
    but_flag: i64,
    name_prefix_offset: u8,
) -> bool {
    if let Some(names) = items.autocpl.as_mut() {
        let off = (name_prefix_offset as usize).min(name.len());
        names.push(name[off..].to_string());
        return true;
    }
    if iconid != ICON_NONE {
        items.has_icon = true;
    }
    if let Some(active) = items.active {
        if pointer == active {
            items.offset_i = items.counted as i32;
        }
        items.counted += 1;
        return true;
    }
    if items.items.len() >= items.maxitem {
        items.more = true;
        return false;
    }
    if items.offset_i > 0 {
        items.offset_i -= 1;
        return true;
    }
    debug_assert_eq!(but_flag & !ALLOWED_ITEM_FLAGS, 0);
    items.items.push(SearchItem {
        name: name.chars().take(items.maxstrlen).collect(),
        pointer,
        icon: iconid,
        but_flag: but_flag & ALLOWED_ITEM_FLAGS,
        name_prefix_offset,
    });
    true
}

pub fn searchbox_size_y() -> i32 {
    SEARCH_ITEMS as i32 * UI_UNIT_Y + 2 * UI_SEARCHBOX_TRIA_H
}
pub fn searchbox_size_x() -> i32 {
    12 * UI_UNIT_X
}

/// Width from items; `text_width` stands in for font measurement.
pub fn searchbox_size_x_from_items(items: &SearchItems, text_width: impl Fn(&str) -> f32) -> i32 {
    let mut box_width = searchbox_size_x();
    for item in &items.items {
        let icon_w = if item.icon == ICON_NONE {
            0.0
        } else {
            (UI_ICON_SIZE + UI_UNIT_X) as f32
        };
        let w = (text_width(&item.name) + UI_UNIT_X as f32 + icon_w) as i32;
        box_width = box_width.max(w);
    }
    box_width.min(searchbox_size_x() * 5)
}

/// `searchbox_size_x_guess`: gather up to 1000 items, empty query.
pub fn searchbox_size_x_guess(
    mut update_fn: impl FnMut(&str, &mut SearchItems, bool),
    text_width: impl Fn(&str) -> f32,
) -> i32 {
    let mut items = SearchItems {
        maxitem: 1000,
        maxstrlen: 256,
        ..Default::default()
    };
    update_fn("", &mut items, true);
    searchbox_size_x_from_items(&items, text_width)
}

pub fn search_items_find_index(items: &SearchItems, name: &str) -> i32 {
    for (i, item) in items.items.iter().enumerate() {
        if item.display_name() == name {
            return i as i32;
        }
    }
    -1
}

#[derive(Clone, Debug, Default)]
pub struct ButtonSearch {
    pub editstr: String,
    pub hardmax: usize,
    pub changed: bool,
    pub flag: i64,
    pub item_active: Option<usize>,
    pub item_active_str: Option<String>,
    pub preview_rows: i32,
    pub preview_cols: i32,
    pub has_optype: bool,
    pub item_sep_string: Option<String>,
}

/// Mirrors `uiSearchboxData`.
#[derive(Clone, Debug)]
pub struct SearchboxData {
    pub bbox: RectI,
    pub zoom: f32,
    pub items: SearchItems,
    pub size_set: bool,
    pub active: i32,
    pub noback: bool,
    pub preview: bool,
    pub use_shortcut_sep: bool,
    pub prv_rows: i32,
    pub prv_cols: i32,
    pub sep_string: Option<String>,
}
impl Default for SearchboxData {
    fn default() -> Self {
        Self {
            bbox: RectI::default(),
            zoom: 1.0,
            items: SearchItems::default(),
            size_set: false,
            active: -1,
            noback: false,
            preview: false,
            use_shortcut_sep: false,
            prv_rows: 0,
            prv_cols: 0,
            sep_string: None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectOutcome {
    Settled,
    NeedsUpdate,
}

/// `searchbox_select`: step active index, scrolling at edges; stepping
/// above first item enters "unset" (-1) only for clearable buttons.
pub fn searchbox_select(data: &mut SearchboxData, but_flag: i64, step: i32) -> SelectOutcome {
    data.active += step;
    let tot = data.items.totitem() as i32;
    if tot == 0 {
        data.active = -1;
    } else if data.active >= tot {
        if data.items.more {
            data.items.offset += 1;
            data.active = tot - 1;
            return SelectOutcome::NeedsUpdate;
        }
        data.active = tot - 1;
    } else if data.active < 0 {
        if data.items.offset > 0 {
            data.items.offset -= 1;
            data.active = 0;
            return SelectOutcome::NeedsUpdate;
        }
        data.active = if but_flag & BUT_VALUE_CLEAR != 0 { -1 } else { 0 };
    }
    SelectOutcome::Settled
}

/// `searchbox_butrect`: rectangle of item `itemnr`, region coords.
pub fn searchbox_butrect(data: &SearchboxData, itemnr: i32) -> RectI {
    let tria_h = data.zoom * UI_SEARCHBOX_TRIA_H as f32;
    let mut rect = data.bbox;
    if data.preview && data.prv_cols > 0 && data.prv_rows > 0 {
        let butw = data.bbox.size_x() / data.prv_cols;
        let buth = ((data.bbox.size_y() as f32 - 2.0 * tria_h) / data.prv_rows as f32) as i32;
        let col = itemnr % data.prv_cols;
        let row = itemnr / data.prv_cols;
        rect.xmin += col * butw;
        rect.xmax = rect.xmin + butw;
        rect.ymax -= tria_h as i32 + row * buth;
        rect.ymin = rect.ymax - buth;
    } else {
        let buth = (data.bbox.size_y() as f32 - 2.0 * tria_h) / SEARCH_ITEMS as f32;
        rect.ymax = data.bbox.ymax - (tria_h + itemnr as f32 * buth) as i32;
        rect.ymin = rect.ymax - buth as i32;
    }
    rect
}

pub fn searchbox_find_index(data: &SearchboxData, name: &str) -> i32 {
    search_items_find_index(&data.items, name)
}
pub fn searchbox_inside(data: &SearchboxData, winrct: RectI, xy: (i32, i32)) -> bool {
    data.bbox.contains(xy.0 - winrct.xmin, xy.1 - winrct.ymin)
}

/// `searchbox_apply`: copy active item into button, stripping prefix
/// and shortcut suffix after the separator char.
pub fn searchbox_apply(but: &mut ButtonSearch, data: &SearchboxData) -> bool {
    but.item_active = None;
    if data.active < 0 {
        return false;
    }
    let Some(item) = data.items.items.get(data.active as usize) else {
        return false;
    };
    let name = item.display_name();
    if but.hardmax != 0 {
        let end = if data.use_shortcut_sep {
            name.rfind(UI_SEP_CHAR).unwrap_or(name.len())
        } else {
            name.len()
        };
        but.editstr = name[..end].chars().take(but.hardmax).collect();
    }
    but.item_active = Some(item.pointer);
    but.item_active_str = Some(item.name.clone());
    true
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SearchEvent {
    WheelUp,
    WheelDown,
    UpArrow,
    DownArrow,
    RightMouse { pressed: bool, xy: (i32, i32) },
    MouseMove { xy: (i32, i32), prev_xy: (i32, i32) },
    Other,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EventResult {
    pub handled: bool,
    pub needs_update: bool,
    pub context_menu_item: Option<usize>,
    pub tooltip_wanted: bool,
}

/// `searchbox_event` core (tooltip timer reported, not started).
pub fn searchbox_event(
    data: &mut SearchboxData,
    but: &mut ButtonSearch,
    winrct: RectI,
    event: SearchEvent,
    has_context_menu: bool,
    tooltips_enabled: bool,
) -> EventResult {
    let mut r = EventResult::default();
    let mut step = |data: &mut SearchboxData, s: i32| {
        r.needs_update = searchbox_select(data, but.flag, s) == SelectOutcome::NeedsUpdate;
        r.handled = true;
    };
    match event {
        SearchEvent::WheelUp | SearchEvent::UpArrow => step(data, -1),
        SearchEvent::WheelDown | SearchEvent::DownArrow => step(data, 1),
        SearchEvent::RightMouse { pressed: true, xy } => {
            if has_context_menu && data.active >= 0 {
                let rect = searchbox_butrect(data, data.active);
                if rect.contains(xy.0 - winrct.xmin, xy.1 - winrct.ymin) {
                    r.context_menu_item = data
                        .items
                        .items
                        .get(data.active as usize)
                        .map(|i| i.pointer);
                    r.handled = r.context_menu_item.is_some();
                }
            }
        }
        SearchEvent::MouseMove { xy, prev_xy } => {
            if xy == prev_xy {
                step(data, 0); // popup under cursor: keep first selected
                return r;
            }
            let mut is_inside = false;
            if winrct.contains(xy.0, xy.1) {
                for a in 0..data.items.totitem() as i32 {
                    if searchbox_butrect(data, a).contains(xy.0 - winrct.xmin, xy.1 - winrct.ymin)
                    {
                        is_inside = true;
                        if data.active != a {
                            data.active = a;
                            step(data, 0);
                        }
                        break;
                    }
                }
            }
            if tooltips_enabled && is_inside && data.active >= 0 {
                if let Some(item) = data.items.items.get(data.active as usize) {
                    but.item_active = Some(item.pointer);
                    r.tooltip_wanted = true;
                }
            }
        }
        _ => {}
    }
    r
}

/// `searchbox_update`: refill via `update_fn`, centering previously
/// active item on first open, then matching the edit string.
pub fn searchbox_update(
    data: &mut SearchboxData,
    but: &ButtonSearch,
    reset: bool,
    mut update_fn: impl FnMut(&str, &mut SearchItems, bool),
) {
    let is_first_search = !but.changed;
    data.items.clear();
    if !reset {
        data.items.offset_i = data.items.offset;
    } else {
        data.items.offset_i = 0;
        data.items.offset = 0;
        data.active = -1;
        if is_first_search {
            if let Some(active_ptr) = but.item_active {
                data.items.active = Some(active_ptr);
                update_fn(&but.editstr, &mut data.items, is_first_search);
                data.items.active = None;
                let tot = data.items.counted as i32;
                if tot > 0 {
                    let maxitem = data.items.maxitem as i32;
                    if data.items.offset_i < maxitem {
                        data.active = data.items.offset_i;
                        data.items.offset_i = 0;
                    } else if tot - data.items.offset_i <= maxitem {
                        data.active = data.items.offset_i - tot + maxitem;
                        data.items.offset_i = tot - maxitem;
                    } else {
                        data.items.offset_i -= maxitem / 2;
                        data.active = maxitem / 2;
                    }
                }
                data.items.offset = data.items.offset_i;
                data.items.clear();
            }
        }
    }
    update_fn(&but.editstr, &mut data.items, is_first_search);
    if reset && data.active == -1 {
        for (a, item) in data.items.items.iter().enumerate() {
            let name = item.display_name();
            let end = if data.use_shortcut_sep {
                name.rfind(UI_SEP_CHAR).unwrap_or(name.len())
            } else {
                name.len()
            };
            if but.editstr == &name[..end] {
                data.active = a as i32;
                break;
            }
        }
        if data.items.totitem() == 1 && !but.editstr.is_empty() {
            data.active = 0;
        }
    }
    let _ = searchbox_select(data, but.flag, 0);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AutocompleteMatch {
    NoMatch,
    Partial,
    Full,
}

/// `searchbox_autocomplete`: longest common prefix of candidates.
pub fn searchbox_autocomplete(
    data: &mut SearchboxData,
    but: &ButtonSearch,
    text: &mut String,
    mut update_fn: impl FnMut(&str, &mut SearchItems, bool),
) -> AutocompleteMatch {
    if text.is_empty() {
        return AutocompleteMatch::NoMatch;
    }
    data.items.autocpl = Some(Vec::new());
    update_fn(&but.editstr, &mut data.items, !but.changed);
    let names = data.items.autocpl.take().unwrap_or_default();
    if names.is_empty() {
        return AutocompleteMatch::NoMatch;
    }
    let mut prefix: Vec<char> = names[0].chars().collect();
    for name in &names[1..] {
        let chars: Vec<char> = name.chars().collect();
        let mut n = 0;
        while n < prefix.len() && n < chars.len() && prefix[n] == chars[n] {
            n += 1;
        }
        prefix.truncate(n);
    }
    let completed: String = prefix.into_iter().collect();
    if completed.len() <= text.len() {
        return if names.iter().any(|n| n == text) {
            AutocompleteMatch::Full
        } else {
            AutocompleteMatch::NoMatch
        };
    }
    let full = names.iter().any(|n| *n == completed);
    *text = completed;
    if full {
        AutocompleteMatch::Full
    } else {
        AutocompleteMatch::Partial
    }
}

/// Clip-triangle anchor points (icon draw omitted).
pub fn searchbox_clip_tri_down_pos(rect: RectI, zoom: f32) -> (f32, f32) {
    (
        (rect.xmin + rect.xmax) as f32 / 2.0 - 0.5 * zoom * UI_ICON_SIZE as f32,
        rect.ymin as f32
            - 0.5 * zoom * (UI_SEARCHBOX_TRIA_H - UI_ICON_SIZE) as f32
            - zoom * UI_ICON_SIZE as f32,
    )
}
pub fn searchbox_clip_tri_up_pos(rect: RectI, zoom: f32) -> (f32, f32) {
    (
        (rect.xmin + rect.xmax) as f32 / 2.0 - 0.5 * zoom * UI_ICON_SIZE as f32,
        rect.ymax as f32 + 0.5 * zoom * (UI_SEARCHBOX_TRIA_H - UI_ICON_SIZE) as f32,
    )
}

/// `searchbox_region_layout_fn` standalone geometry: below button,
/// flip above if off-window, clamp horizontally. (winrct, bbox)
pub fn searchbox_layout(
    but_rect: RectI,
    butregion_winrct: RectI,
    panel_offset: (i32, i32),
    items_width: i32,
    win_width: i32,
) -> (RectI, RectI) {
    let margin = UI_POPUP_MARGIN;
    let mut rect = RectI {
        xmin: but_rect.xmin + panel_offset.0 + butregion_winrct.xmin,
        xmax: but_rect.xmax + panel_offset.0 + butregion_winrct.xmin,
        ymax: but_rect.ymin + panel_offset.1 + butregion_winrct.ymin,
        ymin: but_rect.ymin + panel_offset.1 + butregion_winrct.ymin - searchbox_size_y(),
    };
    if rect.size_x() < items_width {
        rect.xmax = rect.xmin + items_width;
    }
    if rect.xmax > win_width {
        if rect.xmax > win_width + rect.xmin {
            rect.xmax = win_width;
            rect.xmin = 0;
        } else {
            rect.xmin -= rect.xmax - win_width;
            rect.xmax = win_width;
        }
    }
    if rect.ymin < 0 {
        let new_y1 = but_rect.ymax + panel_offset.1 + butregion_winrct.ymin;
        rect.ymax = rect.size_y() + new_y1;
        rect.ymin = new_y1;
    }
    let bbox = RectI {
        xmin: margin,
        xmax: rect.size_x() + margin,
        ymin: margin,
        ymax: rect.size_y() + margin,
    };
    let winrct = RectI {
        xmin: rect.xmin - margin,
        xmax: rect.xmax + margin,
        ymin: rect.ymin - margin,
        ymax: rect.ymax,
    };
    (winrct, bbox)
}

/// `searchbox_create_generic_ex` state setup.
pub fn searchbox_create_generic(
    but: &ButtonSearch,
    aspect: f32,
    in_search_menu: bool,
    use_shortcut_sep: bool,
) -> SearchboxData {
    let mut data = SearchboxData {
        zoom: if aspect != 0.0 { 1.0 / aspect } else { 1.0 },
        noback: in_search_menu,
        use_shortcut_sep: but.has_optype || use_shortcut_sep,
        sep_string: but.item_sep_string.clone(),
        ..Default::default()
    };
    if but.preview_rows > 0 && but.preview_cols > 0 {
        data.preview = true;
        data.prv_rows = but.preview_rows;
        data.prv_cols = but.preview_cols;
        data.items.maxitem = (but.preview_rows * but.preview_cols) as usize;
    }
    data.items.maxstrlen = if but.hardmax == 0 { 256 } else { but.hardmax };
    data
}
pub fn searchbox_create_operator(but: &ButtonSearch, aspect: f32, in_menu: bool) -> SearchboxData {
    searchbox_create_generic(but, aspect, in_menu, true)
}
pub fn searchbox_create_menu(but: &ButtonSearch, aspect: f32) -> SearchboxData {
    searchbox_create_generic(but, aspect, true, false)
}

/// `str_tolower_titlecaps_ascii`: upper-case ASCII words to title case,
/// `_` becomes space; digits/space reset word start.
pub fn str_tolower_titlecaps_ascii(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut prev_delim = true;
    for c in s.chars() {
        let c = if c.is_ascii_uppercase() && !prev_delim {
            c.to_ascii_lowercase()
        } else if c == '_' {
            ' '
        } else {
            c
        };
        prev_delim = c == ' ' || c.is_ascii_digit();
        out.push(c);
    }
    out
}

/// Operator idname split for two-column operator search draw.
pub fn operator_search_split(idname: &str) -> (String, String) {
    match idname.find("_OT_") {
        Some(idx) => (
            str_tolower_titlecaps_ascii(&format!("{}:", &idname[..idx + 1])),
            idname[idx + 4..].to_string(),
        ),
        None => (String::new(), idname.to_string()),
    }
}

pub fn button_search_refresh(
    data: &mut SearchboxData,
    but: &ButtonSearch,
    update_fn: impl FnMut(&str, &mut SearchItems, bool),
) {
    searchbox_update(data, but, false, update_fn);
}

#[cfg(test)]
mod tests {
    use super::*;
    fn fill(items: &mut SearchItems, n: usize) {
        for i in 0..n {
            search_item_add(items, &format!("item{i}"), i, 0, 0, 0);
        }
    }
    #[test]
    fn add_window_and_more() {
        let mut items = SearchItems::default();
        fill(&mut items, 12);
        assert_eq!(items.totitem(), SEARCH_ITEMS);
        assert!(items.more);
    }
    #[test]
    fn offset_skip() {
        let mut items = SearchItems::default();
        items.offset_i = 2;
        fill(&mut items, 3);
        assert_eq!(items.items[0].name, "item2");
    }
    #[test]
    fn select_scrolls_and_unset() {
        let mut data = SearchboxData::default();
        fill(&mut data.items, 3);
        data.items.more = true;
        data.active = 2;
        assert_eq!(searchbox_select(&mut data, 0, 1), SelectOutcome::NeedsUpdate);
        assert_eq!(data.items.offset, 1);
        data.active = 0;
        data.items.offset = 0;
        searchbox_select(&mut data, BUT_VALUE_CLEAR, -1);
        assert_eq!(data.active, -1);
        data.active = 0;
        searchbox_select(&mut data, 0, -1);
        assert_eq!(data.active, 0);
    }
    #[test]
    fn apply_strips_prefix_and_sep() {
        let mut data = SearchboxData {
            use_shortcut_sep: true,
            active: 0,
            ..Default::default()
        };
        search_item_add(
            &mut data.items,
            &format!("preCube{UI_SEP_CHAR}Shift+A"),
            7,
            0,
            BUT_HAS_SEP_CHAR,
            3,
        );
        let mut but = ButtonSearch {
            hardmax: 64,
            ..Default::default()
        };
        assert!(searchbox_apply(&mut but, &data));
        assert_eq!(but.editstr, "Cube");
        assert_eq!(but.item_active, Some(7));
    }
    #[test]
    fn titlecaps_and_operator_split() {
        assert_eq!(str_tolower_titlecaps_ascii("MESH_OT_"), "Mesh Ot ");
        let (pre, rest) = operator_search_split("MESH_OT_add_cube");
        assert_eq!(pre, "Mesh :");
        assert_eq!(rest, "add_cube");
    }
    #[test]
    fn update_centers_active() {
        let mut data = SearchboxData::default();
        let but = ButtonSearch {
            item_active: Some(50),
            hardmax: 64,
            ..Default::default()
        };
        searchbox_update(&mut data, &but, true, |_s, items, _f| {
            for i in 0..100usize {
                if !search_item_add(items, &format!("n{i}"), i, 0, 0, 0) {
                    break;
                }
            }
        });
        assert_eq!(data.active, 5);
        assert_eq!(data.items.items[5].pointer, 50);
    }
    #[test]
    fn autocomplete_extends() {
        let mut data = SearchboxData::default();
        let but = ButtonSearch::default();
        let mut s = "c".to_string();
        let m = searchbox_autocomplete(&mut data, &but, &mut s, |_q, items, _f| {
            search_item_add(items, "cube", 1, 0, 0, 0);
            search_item_add(items, "curve", 2, 0, 0, 0);
        });
        assert_eq!(m, AutocompleteMatch::Partial);
        assert_eq!(s, "cu");
    }
}

//! Workspace layout add/duplicate/delete/cycle over stand-in types.
pub const ORIGINAL_PATH: &str = "source/blender/editors/screen/workspace_layout_edit.cc";
pub const ORIGINAL_LINES: u32 = 219;
pub const STATUS: &str = "written-partial: live Main/Window/screen-change side effects and fullscreen restore omitted";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Screen {
    pub name: String,
    pub used: bool,
    pub winid: i32,
    pub temp: bool,
    pub fullscreen_area: bool,
    pub has_fullscreen_parent: bool,
}
impl Screen {
    pub fn new(name: &str) -> Self {
        Self { name: name.into(), used: false, winid: 0, temp: false,
               fullscreen_area: false, has_fullscreen_parent: false }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Layout { pub name: String, pub screen: Screen }

#[derive(Clone, Debug, Default)]
pub struct WorkSpace {
    pub name: String,
    pub layouts: Vec<Layout>,
    /// Index of layout active in the (single stand-in) window, if any.
    pub active: Option<usize>,
}

/// `workspace_layout_set_poll`: layout may be activated only when its screen
/// is unused, non-temp, not a fullscreen-area screen, and (if it has a
/// fullscreen parent association) not already claimed. Upstream also
/// requires the screen not be the fullscreen parent of another; modelled
/// by `has_fullscreen_parent` being disqualifying only when used.
pub fn workspace_layout_set_poll(layout: &Layout) -> bool {
    let s = &layout.screen;
    !s.used && !s.temp && !s.fullscreen_area
}

/// `ED_workspace_layout_add`: creates screen sized to window, appends layout.
pub fn ed_workspace_layout_add(ws: &mut WorkSpace, name: &str) -> usize {
    ws.layouts.push(Layout { name: name.into(), screen: Screen::new(name) });
    ws.layouts.len() - 1
}

/// `ED_workspace_layout_duplicate`: deep copy appended after original.
pub fn ed_workspace_layout_duplicate(ws: &mut WorkSpace, idx: usize) -> Option<usize> {
    let copy = ws.layouts.get(idx)?.clone();
    ws.layouts.insert(idx + 1, copy);
    if let Some(a) = ws.active { if a > idx { ws.active = Some(a + 1); } }
    Some(idx + 1)
}

/// Find replacement when deleting: search forward then backward for a
/// layout passing set-poll (`workspace_layout_delete_find_new` semantics:
/// circular iteration skipping the doomed layout).
pub fn workspace_layout_delete_find_new(ws: &WorkSpace, old: usize) -> Option<usize> {
    let n = ws.layouts.len();
    if n <= 1 || old >= n { return None; }
    for step in 1..n {
        let cand = (old + step) % n;
        if workspace_layout_set_poll(&ws.layouts[cand]) { return Some(cand); }
    }
    None
}

/// `ED_workspace_layout_delete`: refuses fullscreen-area screens and the
/// last remaining layout; switches active to replacement before removal.
pub fn ed_workspace_layout_delete(ws: &mut WorkSpace, idx: usize) -> bool {
    if idx >= ws.layouts.len() || ws.layouts.len() <= 1 { return false; }
    if ws.layouts[idx].screen.fullscreen_area { return false; }
    if ws.active == Some(idx) {
        match workspace_layout_delete_find_new(ws, idx) {
            Some(new_idx) => ws.active = Some(new_idx),
            None => return false,
        }
    }
    ws.layouts.remove(idx);
    if let Some(a) = ws.active { if a > idx { ws.active = Some(a - 1); } }
    true
}

pub fn screen_is_used_by_other_window(screen: &Screen, winid: i32) -> bool {
    screen.used && screen.winid != winid
}

/// `ED_workspace_screen_change_ensure_unused_layout`: if desired layout's
/// screen is already used elsewhere, find an unused layout circularly;
/// failing that duplicate the fallback layout. Returns chosen index.
pub fn ensure_unused_layout(ws: &mut WorkSpace, desired: usize, fallback: usize, winid: i32) -> Option<usize> {
    if desired >= ws.layouts.len() { return None; }
    if !screen_is_used_by_other_window(&ws.layouts[desired].screen, winid)
        && workspace_layout_set_poll(&ws.layouts[desired]) {
        return Some(desired);
    }
    // Circular search for an unused layout (iter_circular with poll cb:
    // callback returns true to *skip* layouts failing set-poll).
    let n = ws.layouts.len();
    for step in 1..n {
        let cand = (desired + step) % n;
        if workspace_layout_set_poll(&ws.layouts[cand]) { return Some(cand); }
    }
    if fallback < n { ed_workspace_layout_duplicate(ws, fallback) } else { None }
}

/// `ED_workspace_layout_cycle`: direction +1/-1, circular, skipping layouts
/// failing set-poll; no change if none qualifies or only one layout.
pub fn ed_workspace_layout_cycle(ws: &mut WorkSpace, direction: i16) -> bool {
    let n = ws.layouts.len();
    if n <= 1 || direction == 0 { return false; }
    let old = ws.active.unwrap_or(0);
    let step: isize = if direction > 0 { 1 } else { -1 };
    for i in 1..n {
        let cand = (old as isize + step * i as isize).rem_euclid(n as isize) as usize;
        if workspace_layout_set_poll(&ws.layouts[cand]) {
            ws.active = Some(cand);
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    fn ws3() -> WorkSpace {
        let mut ws = WorkSpace::default();
        for n in ["Layout", "Modeling", "Sculpting"] { ed_workspace_layout_add(&mut ws, n); }
        ws.active = Some(0); ws
    }
    #[test] fn add_and_duplicate() {
        let mut ws = ws3();
        assert_eq!(ed_workspace_layout_duplicate(&mut ws, 1), Some(2));
        assert_eq!(ws.layouts.len(), 4);
        assert_eq!(ws.layouts[2].name, "Modeling");
    }
    #[test] fn set_poll_rejects_used_temp_fullscreen() {
        let mut l = Layout { name: "x".into(), screen: Screen::new("x") };
        assert!(workspace_layout_set_poll(&l));
        l.screen.used = true; assert!(!workspace_layout_set_poll(&l));
        l.screen.used = false; l.screen.temp = true; assert!(!workspace_layout_set_poll(&l));
        l.screen.temp = false; l.screen.fullscreen_area = true; assert!(!workspace_layout_set_poll(&l));
    }
    #[test] fn delete_active_switches_first() {
        let mut ws = ws3();
        assert!(ed_workspace_layout_delete(&mut ws, 0));
        assert_eq!(ws.layouts.len(), 2);
        assert_eq!(ws.layouts[ws.active.unwrap()].name, "Modeling");
    }
    #[test] fn delete_last_refused() {
        let mut ws = WorkSpace::default(); ed_workspace_layout_add(&mut ws, "Only"); ws.active = Some(0);
        assert!(!ed_workspace_layout_delete(&mut ws, 0));
    }
    #[test] fn cycle_wraps_and_skips_used() {
        let mut ws = ws3(); ws.layouts[1].screen.used = true;
        assert!(ed_workspace_layout_cycle(&mut ws, 1));
        assert_eq!(ws.active, Some(2));
        assert!(ed_workspace_layout_cycle(&mut ws, 1));
        assert_eq!(ws.active, Some(0)); // wraps, skipping used? 1 used, lands 0? step: 2->0 poll ok
        assert!(ed_workspace_layout_cycle(&mut ws, -1));
        assert_eq!(ws.active, Some(2));
    }
    #[test] fn ensure_unused_duplicates_when_all_used() {
        let mut ws = ws3();
        for l in &mut ws.layouts { l.screen.used = true; l.screen.winid = 9; }
        let got = ensure_unused_layout(&mut ws, 0, 0, 1).unwrap();
        assert_eq!(ws.layouts.len(), 4); assert_eq!(got, 1);
    }
}

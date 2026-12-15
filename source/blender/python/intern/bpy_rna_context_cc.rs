//! Rust port of `source/blender/python/intern/bpy_rna_context.cc`.
//!
//! `Context.temp_override(window, screen, area, region, **keywords)`:
//! a context manager temporarily overriding windowing members (with
//! consistency checks) plus arbitrary context members via a stacked dict,
//! restoring everything on exit. Also `logging_set(enable, hide_missing)`
//! and registration of the `ContextTempOverride` type.
pub const ORIGINAL_PATH: &str = "source/blender/python/intern/bpy_rna_context.cc";
pub const ORIGINAL_LINES: u32 = 874;
pub const STATUS: &str = "written-partial";
// Omitted: CPython GC type, bContext/WM mutation and screen switching
// (C-API runtime / window manager); checks + override/restore logic
// ported over stand-in windowing records.

use std::collections::BTreeMap;

pub const TEMP_OVERRIDE_METHOD: (&str, &str) = ("temp_override", "METH_VARARGS|METH_KEYWORDS");
pub const TEMP_OVERRIDE_KNOWN_KEYWORDS: [&str; 4] = ["window", "screen", "area", "region"];
pub const TEMP_OVERRIDE_TYPE_NAME: &str = "ContextTempOverride";
pub const LOGGING_SET_KEYWORDS: [&str; 2] = ["enable", "hide_missing"];

/// Stand-in windowing graph: windows own screens, screens contain areas,
/// areas contain regions; a screen may be temporary / workspace-less.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Windowing {
    pub windows: Vec<WindowRec>,
    pub screens: Vec<ScreenRec>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct WindowRec { pub id: u64, pub active_screen: Option<u64> }
#[derive(Clone, Debug, PartialEq)]
pub struct ScreenRec {
    pub id: u64,
    pub areas: Vec<AreaRec>,
    pub has_workspace: bool,
    pub is_temporary: bool, // full-screen / temp screens cannot be switched
}
#[derive(Clone, Debug, PartialEq)]
pub struct AreaRec { pub id: u64, pub regions: Vec<u64> }

impl Windowing {
    fn window(&self, id: u64) -> Option<&WindowRec> { self.windows.iter().find(|w| w.id == id) }
    fn screen(&self, id: u64) -> Option<&ScreenRec> { self.screens.iter().find(|s| s.id == id) }
    fn check_window_exists(&self, win: u64) -> bool { self.window(win).is_some() }
    fn check_screen_exists(&self, screen: u64) -> bool { self.screen(screen).is_some() }
    fn check_area_exists(&self, win: Option<u64>, screen: Option<u64>, area: u64) -> bool {
        let screen_id = screen.or_else(|| win.and_then(|w| self.window(w)?.active_screen));
        screen_id.and_then(|s| self.screen(s))
            .is_some_and(|s| s.areas.iter().any(|a| a.id == area))
    }
    fn check_region_exists(&self, screen: Option<u64>, area: Option<u64>, region: u64) -> bool {
        let Some(screen) = screen.and_then(|s| self.screen(s)) else { return false };
        match area {
            Some(a) => screen.areas.iter().find(|x| x.id == a)
                .is_some_and(|x| x.regions.contains(&region)),
            None => screen.areas.iter().any(|x| x.regions.contains(&region)),
        }
    }
    fn screen_switch_supported(&self, screen: u64) -> bool {
        self.screen(screen).is_some_and(|s| !s.is_temporary)
    }
}

/// One member slot: `is_set` distinguishes "override with None" from
/// "not overridden", exactly as the original ContextStore flags.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Slot<T> { pub value: Option<T>, pub is_set: bool }
impl<T: Copy> Slot<T> {
    pub fn set(value: Option<T>) -> Self { Self { value, is_set: true } }
    pub fn resolve(&self, current: Option<T>) -> Option<T> {
        if self.is_set { self.value } else { current }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ContextStore {
    pub window: Slot<u64>,
    pub screen: Slot<u64>,
    pub area: Slot<u64>,
    pub region: Slot<u64>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LoggingOptions { pub enable: bool, pub hide_missing: bool }

/// The temp-override context manager.
#[derive(Clone, Debug, Default)]
pub struct ContextTempOverride {
    pub ctx_temp: ContextStore,
    /// Extra context members (stacked dict upstream).
    pub members: BTreeMap<String, String>,
    pub logging: LoggingOptions,
    saved: Option<(ContextStore, BTreeMap<String, String>)>,
}

impl ContextTempOverride {
    pub fn new(ctx_temp: ContextStore, members: BTreeMap<String, String>) -> Self {
        Self { ctx_temp, members, logging: LoggingOptions::default(), saved: None }
    }

    /// `logging_set(enable, *, hide_missing=False)`.
    pub fn logging_set(&mut self, enable: bool, hide_missing: bool) {
        self.logging = LoggingOptions { enable, hide_missing };
    }

    /// Consistency checks, in the original order with its messages.
    /// `initial` is the context before overriding (for unchanged-member
    /// screen checks); resolved values are passed in.
    pub fn enter_ok_or_error(
        &self, wm: &Windowing, initial_screen: Option<u64>,
        win: Option<u64>, screen: Option<u64>, area: Option<u64>, region: Option<u64>,
    ) -> Result<(), &'static str> {
        if self.ctx_temp.region.is_set {
            if let Some(region) = region {
                if screen.is_none() && area.is_none() {
                    return Err("Region set with screen & area set to None");
                }
                if !wm.check_region_exists(screen, area, region) {
                    return Err("Region not found in area or screen");
                }
            }
        }
        if self.ctx_temp.area.is_set {
            if let Some(area) = area {
                if win.is_none() && screen.is_none() {
                    return Err("Area set with window & screen set to None");
                }
                if !wm.check_area_exists(win, screen, area) {
                    return Err("Area not found in screen");
                }
            }
        }
        if self.ctx_temp.screen.is_set {
            if let Some(screen) = screen {
                let Some(win) = win else { return Err("Screen set with null window") };
                if !wm.check_screen_exists(screen) { return Err("Screen not found"); }
                // Screen-switch checks only when the screen actually changes.
                if initial_screen != Some(screen) {
                    if initial_screen.is_some_and(|s| !wm.screen_switch_supported(s)) {
                        return Err("Overriding context with an active temporary screen \
                                    isn't supported");
                    }
                    if !wm.screen_switch_supported(screen) {
                        return Err("Overriding context with temporary screen isn't supported");
                    }
                    if !wm.screen(screen).is_some_and(|s| s.has_workspace) {
                        return Err("Screen has no workspace");
                    }
                    if wm.windows.iter().any(|w| w.id != win && w.active_screen == Some(screen)) {
                        return Err("Screen is used by another window");
                    }
                }
            }
        }
        if self.ctx_temp.window.is_set {
            if let Some(win) = win {
                if !wm.check_window_exists(win) { return Err("Window not found"); }
            }
        }
        Ok(())
    }

    /// Enter: resolve members (window-only override adopts that window's
    /// active screen), validate, then apply over `current`.
    pub fn enter(&mut self, wm: &Windowing, current: &mut ContextStore,
                 current_members: &mut BTreeMap<String, String>) -> Result<(), &'static str> {
        let cur = |s: Slot<u64>| s.value;
        let win = self.ctx_temp.window.resolve(cur(current.window));
        let mut screen = self.ctx_temp.screen.resolve(cur(current.screen));
        let area = self.ctx_temp.area.resolve(cur(current.area));
        let region = self.ctx_temp.region.resolve(cur(current.region));
        if self.ctx_temp.window.is_set && !self.ctx_temp.screen.is_set {
            screen = win.and_then(|w| wm.window(w)).and_then(|w| w.active_screen);
        }
        self.enter_ok_or_error(wm, cur(current.screen), win, screen, area, region)?;
        self.saved = Some((*current, current_members.clone()));
        if self.ctx_temp.window.is_set { current.window = Slot::set(win); }
        if self.ctx_temp.screen.is_set { current.screen = Slot::set(screen); }
        if self.ctx_temp.area.is_set { current.area = Slot::set(area); }
        if self.ctx_temp.region.is_set { current.region = Slot::set(region); }
        for (k, v) in &self.members { current_members.insert(k.clone(), v.clone()); }
        Ok(())
    }

    /// Exit: restore the saved context (pinning semantics upstream).
    pub fn exit(&mut self, current: &mut ContextStore,
                current_members: &mut BTreeMap<String, String>) {
        if let Some((store, members)) = self.saved.take() {
            *current = store;
            *current_members = members;
        }
    }
}

/// Split known windowing keywords from extra context members, as
/// `bpy_context_temp_override_extract_known_args` does.
pub fn extract_known_args(
    kwargs: &BTreeMap<String, Option<u64>>,
) -> (ContextStore, Vec<String>) {
    let mut store = ContextStore::default();
    let mut extra = Vec::new();
    for (k, v) in kwargs {
        match k.as_str() {
            "window" => store.window = Slot::set(*v),
            "screen" => store.screen = Slot::set(*v),
            "area" => store.area = Slot::set(*v),
            "region" => store.region = Slot::set(*v),
            other => extra.push(other.to_string()),
        }
    }
    (store, extra)
}

/// `bpy_rna_context_types_init`: register ContextTempOverride in bpy.types.
pub fn bpy_rna_context_types_init(types: &mut Vec<&'static str>) {
    if !types.contains(&TEMP_OVERRIDE_TYPE_NAME) { types.push(TEMP_OVERRIDE_TYPE_NAME); }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn wm() -> Windowing {
        Windowing {
            windows: vec![WindowRec { id: 1, active_screen: Some(10) },
                          WindowRec { id: 2, active_screen: Some(20) }],
            screens: vec![
                ScreenRec { id: 10, has_workspace: true, is_temporary: false,
                    areas: vec![AreaRec { id: 100, regions: vec![1000] }] },
                ScreenRec { id: 20, has_workspace: true, is_temporary: false, areas: vec![] },
                ScreenRec { id: 30, has_workspace: false, is_temporary: true, areas: vec![] },
            ],
        }
    }
    #[test]
    fn checks_and_restore() {
        let wm = wm();
        let mut current = ContextStore { window: Slot::set(Some(1)),
            screen: Slot::set(Some(10)), area: Slot::set(Some(100)),
            region: Slot::set(Some(1000)) };
        let mut members = BTreeMap::new();
        // Region without screen/area is rejected.
        let mut bad = ContextTempOverride::new(
            ContextStore { region: Slot::set(Some(1000)), screen: Slot::set(None),
                           area: Slot::set(None), ..Default::default() }, BTreeMap::new());
        assert_eq!(bad.enter(&wm, &mut current, &mut members).unwrap_err(),
                   "Region set with screen & area set to None");
        // Screen used by another window is rejected.
        let mut busy = ContextTempOverride::new(
            ContextStore { screen: Slot::set(Some(20)), ..Default::default() }, BTreeMap::new());
        assert_eq!(busy.enter(&wm, &mut current, &mut members).unwrap_err(),
                   "Screen is used by another window");
        // Valid member override applies and restores.
        let mut ok = ContextTempOverride::new(ContextStore::default(),
            BTreeMap::from([("object".to_string(), "Cube".to_string())]));
        ok.logging_set(true, true);
        ok.enter(&wm, &mut current, &mut members).unwrap();
        assert_eq!(members.get("object").map(String::as_str), Some("Cube"));
        ok.exit(&mut current, &mut members);
        assert!(members.is_empty());
        assert_eq!(current.screen.value, Some(10));
    }
}

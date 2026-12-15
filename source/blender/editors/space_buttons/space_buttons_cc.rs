//! Properties space: tabs, search, regions, listeners, registration.
//! Original: `source/blender/editors/space_buttons/space_buttons.cc` (1196 lines).
//! STATUS: written-partial — omitted: live RNA panel drawing, View2D,
//! message-bus subscriptions, blend read/write of real DNA, keymap binding.
//! Modelled as tab/search logic + region/layout plans over stand-ins.
#![allow(dead_code)]
pub const ORIGINAL_PATH: &str = "source/blender/editors/space_buttons/space_buttons.cc";
pub const ORIGINAL_LINES: u32 = 1196;
pub const STATUS: &str = "written-partial";
// eSpaceButtons_Context verified in DNA_space_enums.h.
pub const BCONTEXT_SEPARATOR: i16 = -1;
pub const BCONTEXT_RENDER: i16 = 0;
pub const BCONTEXT_SCENE: i16 = 1;
pub const BCONTEXT_WORLD: i16 = 2;
pub const BCONTEXT_OBJECT: i16 = 3;
pub const BCONTEXT_DATA: i16 = 4;
pub const BCONTEXT_MATERIAL: i16 = 5;
pub const BCONTEXT_TEXTURE: i16 = 6;
pub const BCONTEXT_PARTICLE: i16 = 7;
pub const BCONTEXT_PHYSICS: i16 = 8;
pub const BCONTEXT_BONE: i16 = 9;
pub const BCONTEXT_MODIFIER: i16 = 10;
pub const BCONTEXT_CONSTRAINT: i16 = 11;
pub const BCONTEXT_BONE_CONSTRAINT: i16 = 12;
pub const BCONTEXT_VIEW_LAYER: i16 = 13;
pub const BCONTEXT_TOOL: i16 = 14;
pub const BCONTEXT_SHADERFX: i16 = 15;
pub const BCONTEXT_OUTPUT: i16 = 16;
pub const BCONTEXT_COLLECTION: i16 = 17;
pub const BCONTEXT_STRIP: i16 = 18;
pub const BCONTEXT_STRIP_MODIFIER: i16 = 19;
pub const BCONTEXT_COMPOSITOR: i16 = 20;
pub const BCONTEXT_TOT: i16 = 21;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TabDef { pub context: i16, pub label: &'static str, pub icon: &'static str }
pub const TABS: &[TabDef] = &[
    TabDef { context: BCONTEXT_TOOL, label: "Tool", icon: "TOOL_SETTINGS" },
    TabDef { context: BCONTEXT_RENDER, label: "Render", icon: "SCENE" },
    TabDef { context: BCONTEXT_OUTPUT, label: "Output", icon: "OUTPUT" },
    TabDef { context: BCONTEXT_VIEW_LAYER, label: "View Layer", icon: "RENDERLAYERS" },
    TabDef { context: BCONTEXT_SCENE, label: "Scene", icon: "SCENE_DATA" },
    TabDef { context: BCONTEXT_WORLD, label: "World", icon: "WORLD" },
    TabDef { context: BCONTEXT_COLLECTION, label: "Collection", icon: "OUTLINER_COLLECTION" },
    TabDef { context: BCONTEXT_OBJECT, label: "Object", icon: "OBJECT_DATA" },
    TabDef { context: BCONTEXT_MODIFIER, label: "Modifiers", icon: "MODIFIER" },
    TabDef { context: BCONTEXT_SHADERFX, label: "Effects", icon: "SHADERFX" },
    TabDef { context: BCONTEXT_PARTICLE, label: "Particles", icon: "PARTICLES" },
    TabDef { context: BCONTEXT_PHYSICS, label: "Physics", icon: "PHYSICS" },
    TabDef { context: BCONTEXT_CONSTRAINT, label: "Constraints", icon: "CONSTRAINT" },
    TabDef { context: BCONTEXT_DATA, label: "Data", icon: "MESH_DATA" },
    TabDef { context: BCONTEXT_BONE, label: "Bone", icon: "BONE_DATA" },
    TabDef { context: BCONTEXT_BONE_CONSTRAINT, label: "Bone Constraints", icon: "CONSTRAINT_BONE" },
    TabDef { context: BCONTEXT_MATERIAL, label: "Material", icon: "MATERIAL" },
    TabDef { context: BCONTEXT_TEXTURE, label: "Texture", icon: "TEXTURE" },
    TabDef { context: BCONTEXT_STRIP, label: "Strip", icon: "SEQUENCE" },
    TabDef { context: BCONTEXT_STRIP_MODIFIER, label: "Strip Modifiers", icon: "MODIFIER" },
    TabDef { context: BCONTEXT_COMPOSITOR, label: "Compositor", icon: "NODE_COMPOSITING" },
];
pub fn tab_def(context: i16) -> Option<&'static TabDef> { TABS.iter().find(|t| t.context == context) }

#[derive(Clone, Debug)]
pub struct SpaceProperties {
    pub mainb: i16, pub mainbo: i16, pub mainbuser: i16, pub pinned: bool,
    pub search: String, pub available: Vec<i16>, pub search_hits: Vec<bool>,
    pub pinned_id: Option<String>,
}
impl Default for SpaceProperties {
    fn default() -> Self {
        Self { mainb: BCONTEXT_RENDER, mainbo: BCONTEXT_RENDER, mainbuser: BCONTEXT_RENDER,
               pinned: false, search: String::new(),
               available: TABS.iter().map(|t| t.context).collect(),
               search_hits: vec![false; BCONTEXT_TOT as usize], pinned_id: None }
    }
}
impl SpaceProperties {
    pub fn is_available(&self, c: i16) -> bool { self.available.contains(&c) }
    pub fn tabs_list(&self, apply_filter: bool) -> Vec<i16> {
        TABS.iter().map(|t| t.context).filter(|c| self.is_available(*c))
            .filter(|c| !apply_filter || self.search.is_empty() || self.tab_has_search_result(*c)).collect()
    }
    pub fn tab_has_search_result(&self, c: i16) -> bool {
        if self.search.is_empty() { return true; }
        usize::try_from(c).ok().and_then(|i| self.search_hits.get(i).copied()).unwrap_or(false)
    }
    pub fn search_string_length(&self) -> usize { self.search.len() }
    pub fn search_string_set(&mut self, v: &str) { self.search = v.into(); }
    pub fn find_new_tab(&self) -> Option<i16> {
        if self.is_available(self.mainb) { return Some(self.mainb); }
        if self.is_available(self.mainbuser) { return Some(self.mainbuser); }
        for pref in [BCONTEXT_OBJECT, BCONTEXT_DATA, BCONTEXT_MATERIAL, BCONTEXT_RENDER] {
            if self.is_available(pref) { return Some(pref); }
        }
        self.tabs_list(false).first().copied()
    }
    pub fn apply_filter(&mut self) {
        if let Some(tab) = self.find_new_tab() { self.mainbo = self.mainb; self.mainb = tab; }
    }
    pub fn set_tab(&mut self, c: i16) -> bool {
        if !self.is_available(c) { return false; }
        self.mainbo = self.mainb; self.mainb = c; self.mainbuser = c; true
    }
}
pub fn property_search_all_tabs(s: &mut SpaceProperties, panels: &[(i16, &[&str])]) -> usize {
    let needle = s.search.to_lowercase();
    for h in s.search_hits.iter_mut() { *h = false; }
    if needle.is_empty() { return 0; }
    let mut total = 0;
    for (context, names) in panels {
        if names.iter().any(|n| n.to_lowercase().contains(&needle)) {
            if let Ok(i) = usize::try_from(*context) {
                if let Some(slot) = s.search_hits.get_mut(i) { *slot = true; total += 1; }
            }
        }
    }
    total
}
pub fn property_search_for_context(s: &SpaceProperties, c: i16) -> bool { s.tab_has_search_result(c) }
pub fn property_search_move_to_next_tab_with_results(s: &mut SpaceProperties) -> Option<i16> {
    let tabs = s.tabs_list(false);
    if tabs.is_empty() || s.search.is_empty() { return None; }
    let start = tabs.iter().position(|c| *c == s.mainb).map(|p| p + 1).unwrap_or(0);
    for k in 0..tabs.len() {
        let cand = tabs[(start + k) % tabs.len()];
        if s.tab_has_search_result(cand) { s.set_tab(cand); return Some(cand); }
    }
    None
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RegionKind { Header, NavigationBar, Main }
#[derive(Clone, Debug, PartialEq)]
pub enum LayoutItem {
    TabButton { context: i16, label: &'static str, icon: &'static str, active: bool },
    SearchField { text: String }, PinToggle { pinned: bool },
    Panel { idname: String }, Label { text: String },
}
pub fn buttons_navigation_bar_region_draw(s: &SpaceProperties) -> Vec<LayoutItem> {
    s.tabs_list(true).iter().filter_map(|c| tab_def(*c))
        .map(|t| LayoutItem::TabButton { context: t.context, label: t.label, icon: t.icon, active: t.context == s.mainb }).collect()
}
pub fn buttons_header_region_draw(s: &SpaceProperties) -> Vec<LayoutItem> {
    vec![LayoutItem::PinToggle { pinned: s.pinned }, LayoutItem::SearchField { text: s.search.clone() }]
}
pub fn buttons_main_region_layout(s: &SpaceProperties, panels: &[&str]) -> Vec<LayoutItem> {
    if s.tabs_list(false).is_empty() { return vec![LayoutItem::Label { text: "No properties available".into() }]; }
    panels.iter().map(|id| LayoutItem::Panel { idname: id.to_string() }).collect()
}
pub fn ed_buttons_visible_tabs_menu(s: &SpaceProperties) -> Vec<LayoutItem> { buttons_navigation_bar_region_draw(s) }
pub fn ed_buttons_navbar_menu(s: &SpaceProperties) -> Vec<LayoutItem> { ed_buttons_visible_tabs_menu(s) }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotifyCategory { Scene, Object, Material, Texture, World, Node, Brush, Space, Workspace, Other }
pub fn buttons_area_listener(mainb: i16, cat: NotifyCategory) -> bool {
    match cat {
        NotifyCategory::Space | NotifyCategory::Workspace => true,
        NotifyCategory::Material => mainb == BCONTEXT_MATERIAL || mainb == BCONTEXT_TEXTURE,
        NotifyCategory::Texture => mainb == BCONTEXT_TEXTURE,
        NotifyCategory::World => mainb == BCONTEXT_WORLD,
        NotifyCategory::Object => matches!(mainb, BCONTEXT_OBJECT | BCONTEXT_DATA | BCONTEXT_MODIFIER | BCONTEXT_CONSTRAINT | BCONTEXT_PARTICLE | BCONTEXT_PHYSICS | BCONTEXT_BONE | BCONTEXT_BONE_CONSTRAINT | BCONTEXT_MATERIAL),
        NotifyCategory::Scene => matches!(mainb, BCONTEXT_RENDER | BCONTEXT_OUTPUT | BCONTEXT_SCENE | BCONTEXT_VIEW_LAYER),
        NotifyCategory::Node | NotifyCategory::Brush => matches!(mainb, BCONTEXT_TOOL | BCONTEXT_TEXTURE | BCONTEXT_MATERIAL),
        NotifyCategory::Other => false,
    }
}
pub fn buttons_main_region_listener(mainb: i16, cat: NotifyCategory) -> bool { buttons_area_listener(mainb, cat) }

#[derive(Clone, Debug, PartialEq)]
pub struct RegionTypeDef { pub kind: RegionKind, pub draw: &'static str, pub init: &'static str, pub listener: &'static str, pub keymap: &'static str }
pub fn buttons_space_type_regions() -> Vec<RegionTypeDef> {
    vec![
        RegionTypeDef { kind: RegionKind::Header, draw: "buttons_header_region_draw", init: "buttons_header_region_init", listener: "buttons_area_listener", keymap: "ED_KEYMAP_HEADER" },
        RegionTypeDef { kind: RegionKind::NavigationBar, draw: "buttons_navigation_bar_region_draw", init: "buttons_navigation_bar_region_init", listener: "buttons_area_listener", keymap: "ED_KEYMAP_NAVBAR" },
        RegionTypeDef { kind: RegionKind::Main, draw: "buttons_main_region_layout", init: "buttons_main_region_init", listener: "buttons_main_region_listener", keymap: "ED_KEYMAP_UI" },
    ]
}
pub const OPERATORS: &[&str] = &["SCREEN_OT_region_toggle"];
pub const KEYMAPS: &[&str] = &["ED_KEYMAP_UI", "ED_KEYMAP_HEADER", "ED_KEYMAP_NAVBAR", "ED_KEYMAP_VIEW2D", "ED_KEYMAP_FRAMES"];
pub fn buttons_init() -> SpaceProperties { SpaceProperties::default() }
pub fn buttons_free(_s: SpaceProperties) {}
pub fn buttons_area_redraw() -> bool { true }
pub fn buttons_id_remap(pinned: Option<&str>, old: &str, new: Option<&str>) -> Option<String> {
    match pinned { Some(p) if p == old => new.map(str::to_string), Some(p) => Some(p.into()), None => None }
}
pub fn buttons_foreach_id(s: &SpaceProperties) -> Vec<String> { s.pinned_id.iter().cloned().collect() }
pub fn buttons_space_blend_write(s: &SpaceProperties) -> (i16, i16, bool) { (s.mainb, s.mainbuser, s.pinned) }
pub fn buttons_space_blend_read_data(d: (i16, i16, bool)) -> SpaceProperties {
    let mut s = SpaceProperties::default();
    s.mainb = if (0..BCONTEXT_TOT).contains(&d.0) { d.0 } else { BCONTEXT_RENDER };
    s.mainbuser = if (0..BCONTEXT_TOT).contains(&d.1) { d.1 } else { s.mainb };
    s.pinned = d.2; s
}
pub fn buttons_space_blend_read_after_liblink(s: &mut SpaceProperties) { s.apply_filter(); }
pub const SPACE_TYPE_NAME: &str = "Properties";
pub fn ed_spacetype_buttons() -> (&'static str, Vec<RegionTypeDef>) { (SPACE_TYPE_NAME, buttons_space_type_regions()) }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn tabs_and_search() {
        let mut s = SpaceProperties::default();
        s.available = vec![BCONTEXT_RENDER, BCONTEXT_OBJECT, BCONTEXT_MATERIAL];
        assert_eq!(s.tabs_list(false).len(), 3);
        s.search_string_set("rough");
        assert_eq!(property_search_all_tabs(&mut s, &[(BCONTEXT_MATERIAL, &["Roughness"]), (BCONTEXT_RENDER, &["Samples"])]), 1);
        assert_eq!(property_search_move_to_next_tab_with_results(&mut s), Some(BCONTEXT_MATERIAL));
    }
    #[test] fn listener_and_blend() {
        assert!(buttons_area_listener(BCONTEXT_TEXTURE, NotifyCategory::Texture));
        assert!(!buttons_area_listener(BCONTEXT_RENDER, NotifyCategory::Texture));
        assert_eq!(buttons_space_blend_read_data((99, BCONTEXT_OBJECT, true)).mainb, BCONTEXT_RENDER);
        assert_eq!(BCONTEXT_TOT, 21);
    }
}

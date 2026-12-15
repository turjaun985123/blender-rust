//! UI-list type registry (stand-in port).
//! The global map becomes an owned registry; screens/areas/regions are
//! plain records so unlinking can clear type references without freeing
//! the stored lists themselves.
pub const ORIGINAL_PATH: &str = "source/blender/windowmanager/intern/wm_uilist_type.cc";
pub const ORIGINAL_LINES: u32 = 177;
pub const STATUS: &str = "written-partial: global registry and Main/screen graph modelled as owned records";
pub const UI_MAX_NAME_STR: usize = 256;

#[derive(Clone, Debug, PartialEq)]
pub struct UiListType {
    pub idname: String,
    pub has_rna_ext_free: bool,
    pub rna_ext_freed: bool,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UiList { pub type_idname: Option<String>, pub list_id: String }
#[derive(Clone, Debug, Default)]
pub struct Region { pub ui_lists: Vec<UiList> }
#[derive(Clone, Debug, Default)]
pub struct SpaceLink { pub regionbase: Vec<Region> }
#[derive(Clone, Debug, Default)]
pub struct Area {
    /// First space uses the area's own regionbase, later spaces their own.
    pub regionbase: Vec<Region>,
    pub spacedata: Vec<SpaceLink>,
}
#[derive(Clone, Debug, Default)]
pub struct Screen { pub areabase: Vec<Area>, pub regionbase: Vec<Region> }
#[derive(Clone, Debug, Default)]
pub struct WindowRec { pub global_areas: Vec<Area> }
#[derive(Clone, Debug, Default)]
pub struct MainRec { pub windows: Vec<WindowRec>, pub screens: Vec<Screen> }

#[derive(Default)]
pub struct UiListTypeRegistry {
    types: Vec<UiListType>,
    pub reserved: usize,
    pub unknown_lookups: Vec<String>,
}
impl UiListTypeRegistry {
    pub fn wm_uilisttype_init(&mut self) { self.reserved = 16; }
    pub fn wm_uilisttype_add(&mut self, ult: UiListType) -> bool {
        self.types.push(ult); true
    }
    pub fn wm_uilisttype_find(&mut self, idname: &str, quiet: bool) -> Option<&UiListType> {
        if !idname.is_empty() {
            if let Some(t) = self.types.iter().find(|t| t.idname == idname) { return Some(t); }
        }
        if !quiet { self.unknown_lookups.push(format!("search for unknown uilisttype {idname}")); }
        None
    }
    fn unlink_from_region(ult: &str, region: &mut Region) {
        for list in &mut region.ui_lists {
            if list.type_idname.as_deref() == Some(ult) { list.type_idname = None; }
        }
    }
    fn unlink_from_area(ult: &str, area: &mut Area) {
        for (i, space) in area.spacedata.iter_mut().enumerate() {
            if i == 0 {
                for r in &mut area.regionbase { Self::unlink_from_region(ult, r); }
            } else {
                for r in &mut space.regionbase { Self::unlink_from_region(ult, r); }
            }
        }
        if area.spacedata.is_empty() {
            for r in &mut area.regionbase { Self::unlink_from_region(ult, r); }
        }
    }
    fn unlink(&self, main: &mut MainRec, ult: &str) {
        for win in &mut main.windows {
            for area in &mut win.global_areas { Self::unlink_from_area(ult, area); }
        }
        for screen in &mut main.screens {
            for area in &mut screen.areabase { Self::unlink_from_area(ult, area); }
            for region in &mut screen.regionbase { Self::unlink_from_region(ult, region); }
        }
    }
    /// Unlink everywhere, remove from the registry and drop the type.
    /// Returns whether it was registered.
    pub fn wm_uilisttype_remove_ptr(&mut self, main: &mut MainRec, idname: &str) -> bool {
        self.unlink(main, idname);
        if let Some(pos) = self.types.iter().position(|t| t.idname == idname) {
            self.types.remove(pos); true
        } else { false }
    }
    pub fn wm_uilisttype_free(&mut self) {
        for t in &mut self.types {
            if t.has_rna_ext_free { t.rna_ext_freed = true; }
        }
        self.types.clear();
    }
    pub fn len(&self) -> usize { self.types.len() }
}
/// Full list id: type idname, underscore, list id (truncated to buffer size).
pub fn wm_uilisttype_to_full_list_id(type_idname: &str, list_id: Option<&str>) -> String {
    let mut s = format!("{}_{}", type_idname, list_id.unwrap_or(""));
    s.truncate(UI_MAX_NAME_STR - 1);
    s
}
/// Recover the list id part; the separator must sit right after the type name.
pub fn wm_uilisttype_list_id_get<'a>(ult_idname: &str, list: &'a UiList) -> Option<&'a str> {
    let rest = list.list_id.strip_prefix(ult_idname)?;
    rest.strip_prefix('_')
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn registry_and_ids() {
        let mut reg = UiListTypeRegistry::default();
        reg.wm_uilisttype_init(); assert_eq!(reg.reserved, 16);
        assert!(reg.wm_uilisttype_add(UiListType { idname: "MY_UL_list".into(),
            has_rna_ext_free: true, rna_ext_freed: false }));
        assert!(reg.wm_uilisttype_find("MY_UL_list", false).is_some());
        assert!(reg.wm_uilisttype_find("", true).is_none());
        assert!(reg.wm_uilisttype_find("nope", false).is_none());
        assert_eq!(reg.unknown_lookups.len(), 1);
        let full = wm_uilisttype_to_full_list_id("MY_UL_list", Some("main"));
        assert_eq!(full, "MY_UL_list_main");
        let list = UiList { type_idname: Some("MY_UL_list".into()), list_id: full };
        assert_eq!(wm_uilisttype_list_id_get("MY_UL_list", &list), Some("main"));
    }
    #[test] fn remove_unlinks_but_keeps_lists() {
        let mut reg = UiListTypeRegistry::default();
        reg.wm_uilisttype_add(UiListType { idname: "T".into(), has_rna_ext_free: false, rna_ext_freed: false });
        let mut main = MainRec::default();
        main.screens.push(Screen { areabase: vec![], regionbase: vec![Region {
            ui_lists: vec![UiList { type_idname: Some("T".into()), list_id: "T_a".into() }] }] });
        assert!(reg.wm_uilisttype_remove_ptr(&mut main, "T"));
        let list = &main.screens[0].regionbase[0].ui_lists[0];
        assert!(list.type_idname.is_none() && list.list_id == "T_a");
        assert_eq!(reg.len(), 0);
    }
}

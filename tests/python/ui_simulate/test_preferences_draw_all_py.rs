//! Drawing every Preferences section, expanding add-ons in ADDONS.
pub const ORIGINAL_PATH: &str = "tests/python/ui_simulate/test_preferences_draw_all.py";
pub const ORIGINAL_LINES: u32 = 70;
pub const STATUS: &str = "written-partial: section drawing replaced by section-walk state";
#[derive(Clone, Debug)]
pub struct Window { pub areas: Vec<&'static str> }
pub fn find_preferences_window(windows: &[Window]) -> Option<(usize, &'static str)> {
    windows.iter().enumerate().find_map(|(i,w)|
        w.areas.iter().find(|a| **a=="PREFERENCES").map(|a| (i,*a)))
}
#[derive(Clone, Debug)]
pub struct Preferences { pub use_preferences_save: bool,
    pub show_addons_enabled_only: bool, pub active_section: String }
#[derive(Clone, Debug)]
pub struct Addon { pub module: &'static str, pub show_expanded: bool }
pub fn sections_to_draw(sections: &[&str], version_cycle: &str) -> Vec<String> {
    sections.iter().filter(|s| !(**s=="EXPERIMENTAL" && version_cycle!="alpha"))
        .map(|s| s.to_string()).collect()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn test_preferences_draw_all() {
        let mut windows = vec![Window{areas:vec!["VIEW_3D","PROPERTIES"]}];
        windows.push(Window{areas:vec!["PREFERENCES"]}); // userpref_show
        let found = find_preferences_window(&windows);
        assert!(found.is_some(), "Preferences window was not opened");
        assert_eq!(found.unwrap().1, "PREFERENCES");
        let mut prefs = Preferences{use_preferences_save:true,
            show_addons_enabled_only:true,active_section:"INTERFACE".into()};
        let (orig_save, orig_only) = (prefs.use_preferences_save, prefs.show_addons_enabled_only);
        prefs.use_preferences_save = false; prefs.show_addons_enabled_only = false;
        let addons = [Addon{module:"io_scene_gltf2",show_expanded:false},
                      Addon{module:"cycles",show_expanded:true}];
        let mut expanded = Vec::new(); let mut drawn = Vec::new();
        for section in sections_to_draw(&["INTERFACE","ADDONS","EXPERIMENTAL"], "release") {
            prefs.active_section = section.clone(); drawn.push(section.clone());
            if section=="ADDONS" {
                for a in &addons { if !a.show_expanded { expanded.push(a.module); } }
            }
        }
        assert_eq!(drawn, vec!["INTERFACE","ADDONS"]); // EXPERIMENTAL skipped off-alpha
        assert_eq!(expanded, vec!["io_scene_gltf2"]);
        assert_eq!(sections_to_draw(&["EXPERIMENTAL"],"alpha"), vec!["EXPERIMENTAL"]);
        prefs.use_preferences_save = orig_save;
        prefs.show_addons_enabled_only = orig_only;
        assert!(prefs.use_preferences_save && prefs.show_addons_enabled_only);
    }
}

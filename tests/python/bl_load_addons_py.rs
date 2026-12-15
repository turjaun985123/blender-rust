//! Rust stand-in conversion of upstream Blender test `tests/python/bl_load_addons.py`.
//! Original test intent, names, setup and assertions are preserved over
//! self-contained models; no live Blender/Python runtime is required.

pub const ORIGINAL_PATH: &str = "tests/python/bl_load_addons.py";
pub const ORIGINAL_LINES: u32 = 133;
pub const STATUS: &str = "written-partial: enabling real add-ons via addon_utils replaced by registry stand-in";

use std::collections::BTreeSet;
#[derive(Clone, Debug)]
pub struct AddonModule { pub name: String, pub file: String, pub loadable: bool }
#[derive(Default, Clone, Copy)]
pub struct BuildOptions { pub cycles: bool, pub freestyle: bool, pub xr_openxr: bool }
pub fn init_addon_exclusions(opts: BuildOptions) -> BTreeSet<String> {
    let mut ex = BTreeSet::new();
    if !opts.cycles { ex.insert("cycles".into()); }
    if !opts.freestyle { ex.insert("render_freestyle_svg".into()); }
    if !opts.xr_openxr { ex.insert("viewport_vr_preview".into()); }
    ex
}
pub fn addon_modules_sorted(modules: &[AddonModule], exclude_dirs: &[&str],
                            exclude: &BTreeSet<String>) -> Vec<AddonModule> {
    let mut mods: Vec<_> = modules.iter()
        .filter(|m| !exclude_dirs.iter().any(|d| m.file.starts_with(d)))
        .filter(|m| !exclude.contains(&m.name))
        .cloned().collect();
    mods.sort_by(|a,b| a.name.cmp(&b.name)); mods
}
#[derive(Default)]
pub struct Preferences { pub enabled: BTreeSet<String>, pub reload_count: usize }
impl Preferences {
    pub fn disable_addons(&mut self) { self.enabled.clear(); }
    pub fn enable(&mut self, m: &AddonModule) {
        if m.loadable { self.enabled.insert(m.name.clone()); }
    }
    pub fn disable(&mut self, name: &str) { self.enabled.remove(name); }
}
/// Returns names that failed to load.
pub fn test_load_addons(prefs: &mut Preferences, modules: &[AddonModule],
                        exclude: &BTreeSet<String>) -> Vec<String> {
    prefs.disable_addons();
    assert!(prefs.enabled.is_empty());
    let mut fail = Vec::new();
    for m in modules {
        prefs.enable(m);
        if !prefs.enabled.contains(&m.name) && !exclude.contains(&m.name) {
            fail.push(m.name.clone());
        }
    }
    fail
}
pub fn reload_addons(prefs: &mut Preferences, modules: &mut Vec<AddonModule>,
                     do_reload: bool, do_reverse: bool) {
    prefs.disable_addons();
    for _ in 0..2 {
        for m in modules.iter() {
            prefs.enable(m);
            assert!(prefs.enabled.contains(&m.name), "{}", m.name);
        }
        for m in modules.iter() {
            prefs.disable(&m.name);
            assert!(!prefs.enabled.contains(&m.name));
            if do_reload { prefs.reload_count += 1; }
        }
        if do_reverse { modules.reverse(); }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn mods() -> Vec<AddonModule> {
        vec![
            AddonModule{name:"node_wrangler".into(),file:"/scripts/addons/nw.py".into(),loadable:true},
            AddonModule{name:"cycles".into(),file:"/scripts/addons/cycles.py".into(),loadable:true},
            AddonModule{name:"user_addon".into(),file:"/home/user/scripts/ua.py".into(),loadable:true},
            AddonModule{name:"broken".into(),file:"/scripts/addons/broken.py".into(),loadable:false},
        ]
    }
    #[test] fn exclusions_follow_build_options() {
        let ex = init_addon_exclusions(BuildOptions::default());
        assert!(ex.contains("cycles") && ex.contains("render_freestyle_svg")
                && ex.contains("viewport_vr_preview"));
        let all = init_addon_exclusions(BuildOptions{cycles:true,freestyle:true,xr_openxr:true});
        assert!(all.is_empty());
    }
    #[test] fn modules_sorted_and_filtered() {
        let ex = init_addon_exclusions(BuildOptions{cycles:true,freestyle:true,xr_openxr:true});
        let sorted = addon_modules_sorted(&mods(), &["/home/user/scripts"], &ex);
        let names: Vec<_> = sorted.iter().map(|m| m.name.as_str()).collect();
        assert_eq!(names, vec!["broken","cycles","node_wrangler"]);
    }
    #[test] fn test_load_addons_reports_failures() {
        let ex = BTreeSet::new();
        let mut prefs = Preferences::default();
        let fail = test_load_addons(&mut prefs, &mods(), &ex);
        assert_eq!(fail, vec!["broken".to_string()]);
        assert!(prefs.enabled.contains("node_wrangler"));
    }
    #[test] fn reload_addons_cycles_twice_both_orders() {
        let mut prefs = Preferences::default();
        let mut ok: Vec<_> = mods().into_iter().filter(|m| m.loadable).collect();
        reload_addons(&mut prefs, &mut ok, false, false);
        assert!(prefs.enabled.is_empty());
        reload_addons(&mut prefs, &mut ok, false, true);
        reload_addons(&mut prefs, &mut ok, true, true);
        assert!(prefs.reload_count > 0);
        assert!(prefs.enabled.is_empty());
    }
}

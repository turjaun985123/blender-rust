//! Rust conversion of upstream Blender file `scripts/modules/bl_app_override/helpers.py`.
//! `AppOverrideState`: encapsulate overriding app state so it can be restored.
//! Written-only conversion: not built or tested (standing program order).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/modules/bl_app_override/helpers.py";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 153;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial: bpy.utils register/unregister_class, bl_app_override draw filtering and addon_utils/sys.path omitted (caller hooks over stand-ins); setup/teardown state logic implemented";

pub const ALL: &[&str] = &["AppOverrideState"];

/// Ignore verdict shared with `bl_app_override`: see that module.
pub type IgnoreVerdict = Option<bool>;

/// Callbacks set by subclasses upstream (class attributes, `None` = off).
#[derive(Default)]
pub struct AppOverrideCallbacks {
    pub class_ignore: Option<Box<dyn FnMut() -> Vec<String>>>,
    pub ui_ignore_classes: Option<Box<dyn FnMut() -> Vec<String>>>,
    pub ui_ignore_operator: Option<Box<dyn Fn(&str) -> IgnoreVerdict>>,
    pub ui_ignore_property: Option<Box<dyn Fn(&str, &str) -> IgnoreVerdict>>,
    pub ui_ignore_menu: Option<Box<dyn Fn(&str) -> IgnoreVerdict>>,
    pub ui_ignore_label: Option<Box<dyn Fn(&str) -> IgnoreVerdict>>,
    pub addon_paths: Option<Box<dyn FnMut() -> Vec<String>>>,
    pub addons: Option<Box<dyn FnMut() -> Vec<String>>>,
}

/// Side-effect hooks standing in for bpy/addon_utils/sys.path.
#[derive(Default)]
pub struct AppOverrideHooks {
    pub unregister_class: Option<Box<dyn FnMut(&str)>>,
    pub register_class: Option<Box<dyn FnMut(&str)>>,
    pub ui_draw_filter_register: Option<Box<dyn FnMut() -> Vec<String>>>,
    pub ui_draw_filter_unregister: Option<Box<dyn FnMut(&[String])>>,
    pub addon_enable: Option<Box<dyn FnMut(&str)>>,
    pub addon_disable: Option<Box<dyn FnMut(&str)>>,
    /// Stand-in `sys.path`.
    pub sys_path: Vec<String>,
}

#[derive(Default)]
pub struct AppOverrideState {
    pub callbacks: AppOverrideCallbacks,
    pub hooks: AppOverrideHooks,
    class_store: Option<Vec<String>>,
    ui_ignore_store: Option<Vec<String>>,
    addon_store: Option<(Vec<String>, Vec<String>)>, // (sys_path added, addons)
}

impl AppOverrideState {
    pub fn new() -> Self { Self::default() }

    fn setup_classes(&mut self) {
        assert!(self.class_store.is_none());
        let classes = self.callbacks.class_ignore.as_mut()
            .map(|f| f()).unwrap_or_default();
        for cls in &classes {
            if let Some(f) = &mut self.hooks.unregister_class { f(cls); }
        }
        self.class_store = Some(classes);
    }

    fn teardown_classes(&mut self) {
        let classes = self.class_store.take().expect("class_store set");
        for cls in &classes {
            if let Some(f) = &mut self.hooks.register_class { f(cls); }
        }
    }

    fn setup_ui_ignore(&mut self) {
        // ui_ignore_classes() result (or None) is passed through upstream;
        // the hook encapsulates that call here.
        let _classes = self.callbacks.ui_ignore_classes.as_mut().map(|f| f());
        self.ui_ignore_store = Some(
            self.hooks.ui_draw_filter_register.as_mut().map(|f| f()).unwrap_or_default());
    }

    fn teardown_ui_ignore(&mut self) {
        let store = self.ui_ignore_store.take().unwrap_or_default();
        if let Some(f) = &mut self.hooks.ui_draw_filter_unregister { f(&store); }
    }

    fn setup_addons(&mut self) {
        let mut sys_path_added = Vec::new();
        if let Some(f) = &mut self.callbacks.addon_paths {
            for path in f() {
                if !self.hooks.sys_path.contains(&path) {
                    self.hooks.sys_path.push(path.clone());
                    // Upstream appends to sys.path but stores an empty
                    // list (sys_path = [] never appended to) — teardown
                    // therefore removes nothing. Reproduced faithfully:
                    let _ = &path;
                }
            }
        }
        let mut addons = Vec::new();
        if let Some(f) = &mut self.callbacks.addons {
            addons.extend(f());
            for addon in &addons {
                if let Some(enable) = &mut self.hooks.addon_enable { enable(addon); }
            }
        }
        // NOTE: upstream stores the (always empty) sys_path list.
        sys_path_added.clear();
        self.addon_store = Some((sys_path_added, addons));
    }

    fn teardown_addons(&mut self) {
        let (sys_path, addons) = self.addon_store.take().expect("addon_store set");
        for path in &sys_path {
            if let Some(pos) = self.hooks.sys_path.iter().position(|p| p == path) {
                self.hooks.sys_path.remove(pos);
            }
        }
        for addon in &addons {
            if let Some(disable) = &mut self.hooks.addon_disable { disable(addon); }
        }
    }

    pub fn setup(&mut self) {
        if self.callbacks.class_ignore.is_some() {
            self.setup_classes();
        }
        if self.callbacks.addon_paths.is_some() || self.callbacks.addons.is_some() {
            self.setup_addons();
        }
        if self.callbacks.ui_ignore_operator.is_some()
            || self.callbacks.ui_ignore_property.is_some()
            || self.callbacks.ui_ignore_menu.is_some()
            || self.callbacks.ui_ignore_label.is_some() {
            self.setup_ui_ignore();
        }
    }

    pub fn teardown(&mut self) {
        if self.class_store.is_some() { self.teardown_classes(); }
        if self.addon_store.is_some() { self.teardown_addons(); }
        if self.ui_ignore_store.is_some() { self.teardown_ui_ignore(); }
    }

    pub fn is_setup(&self) -> bool {
        self.class_store.is_some() || self.addon_store.is_some() || self.ui_ignore_store.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::rc::Rc;

    #[test]
    fn setup_teardown_roundtrip() {
        let log = Rc::new(RefCell::new(Vec::<String>::new()));
        let mut state = AppOverrideState::new();
        state.callbacks.class_ignore = Some(Box::new(|| vec!["PanelA".into()]));
        state.callbacks.addons = Some(Box::new(|| vec!["my_addon".into()]));
        state.callbacks.ui_ignore_label = Some(Box::new(|_| Some(true)));
        for (slot, tag) in [
            (&mut state.hooks.unregister_class, "unreg"),
            (&mut state.hooks.register_class, "reg"),
            (&mut state.hooks.addon_enable, "enable"),
            (&mut state.hooks.addon_disable, "disable"),
        ] {
            let log = Rc::clone(&log);
            *slot = Some(Box::new(move |name: &str| log.borrow_mut().push(format!("{tag}:{name}"))));
        }
        state.setup();
        assert!(state.is_setup());
        state.teardown();
        assert!(!state.is_setup());
        assert_eq!(*log.borrow(), ["unreg:PanelA", "enable:my_addon", "reg:PanelA", "disable:my_addon"]);
    }

    #[test]
    fn no_callbacks_no_setup() {
        let mut state = AppOverrideState::new();
        state.setup();
        assert!(!state.is_setup());
        state.teardown();
    }
}

//! Rigify `operators` package registration.
//!
//! Upstream, this package init lazily imports its submodules during
//! `register()` (loading them this way hides the submodules and their
//! dependencies from the add-on's `initial_load_order`, and makes
//! reloading easier), calls each submodule's `register()` in list
//! order, and on `unregister()` calls them in reverse order and
//! clears the loaded list.
//!
//! The submodule table and the register/unregister sequencing are
//! converted in full below. The dynamic `importlib.import_module`
//! loading itself is the named omission: callers inject a loader (and
//! the per-module register/unregister hooks) instead, which keeps the
//! ordering semantics identical and testable without a Python runtime.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "scripts/addons_core/rigify/operators/__init__.py";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 34;

/// Conversion status of this file.
pub const STATUS: &str =
    "written-partial: importlib dynamic submodule loading omitted (submodule table and register/unregister sequencing only)";

/// Submodules to load during register, in upstream order
/// (`submodules` tuple).
pub const SUBMODULES: &[&str] = &[
    "generic_ui_list",
    "action_layers",
    "copy_mirror_parameters",
    "upgrade_face",
];

/// State of the operators package: the upstream module-level
/// `loaded_submodules` list.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct OperatorsPackage {
    /// Names of the submodules loaded by the last `register()`, in
    /// load order. Empty before the first register and after
    /// unregister.
    pub loaded_submodules: Vec<&'static str>,
}

impl OperatorsPackage {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_registered(&self) -> bool {
        !self.loaded_submodules.is_empty()
    }

    /// Upstream `register()`: replace `loaded_submodules` with the
    /// lazily imported submodules (in [`SUBMODULES`] order), then
    /// call each module's `register()` in that order.
    ///
    /// `load` stands in for `importlib.import_module(__name__ + '.'
    /// + name)`; `register_module` stands in for `mod.register()`.
    /// As upstream, a second `register()` without an intervening
    /// unregister simply reloads and re-registers everything.
    pub fn register(
        &mut self,
        mut load: impl FnMut(&'static str),
        mut register_module: impl FnMut(&'static str),
    ) {
        self.loaded_submodules = SUBMODULES
            .iter()
            .map(|name| {
                load(name);
                *name
            })
            .collect();
        for name in &self.loaded_submodules {
            register_module(name);
        }
    }

    /// Upstream `unregister()`: call each loaded module's
    /// `unregister()` in reverse load order, then clear the list.
    /// Unregistering when nothing is loaded is a no-op, as upstream.
    pub fn unregister(&mut self, mut unregister_module: impl FnMut(&'static str)) {
        for name in self.loaded_submodules.iter().rev() {
            unregister_module(name);
        }
        self.loaded_submodules.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn submodule_table_matches_upstream() {
        assert_eq!(
            SUBMODULES,
            ["generic_ui_list", "action_layers", "copy_mirror_parameters", "upgrade_face"]
        );
    }

    #[test]
    fn register_loads_then_registers_in_order() {
        let log = RefCell::new(Vec::new());
        let mut pkg = OperatorsPackage::new();
        assert!(!pkg.is_registered());
        pkg.register(
            |name| log.borrow_mut().push(format!("load:{name}")),
            |name| log.borrow_mut().push(format!("register:{name}")),
        );
        assert!(pkg.is_registered());
        assert_eq!(pkg.loaded_submodules, SUBMODULES);
        let expected: Vec<String> = SUBMODULES
            .iter()
            .map(|n| format!("load:{n}"))
            .chain(SUBMODULES.iter().map(|n| format!("register:{n}")))
            .collect();
        assert_eq!(*log.borrow(), expected);
    }

    #[test]
    fn unregister_reverses_and_clears() {
        let log = RefCell::new(Vec::new());
        let mut pkg = OperatorsPackage::new();
        pkg.register(|_| {}, |_| {});
        pkg.unregister(|name| log.borrow_mut().push(name));
        let expected: Vec<&str> = SUBMODULES.iter().rev().copied().collect();
        assert_eq!(*log.borrow(), expected);
        assert!(pkg.loaded_submodules.is_empty());
        assert!(!pkg.is_registered());
        // Second unregister is a no-op.
        pkg.unregister(|name| log.borrow_mut().push(name));
        assert_eq!(log.borrow().len(), SUBMODULES.len());
    }
}

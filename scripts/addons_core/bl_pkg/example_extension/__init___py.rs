//! Example extension package: the smallest possible add-on, whose whole
//! behaviour is announcing registration and unregistration by package name.
//! SPDX-License-Identifier: GPL-2.0-or-later
pub const ORIGINAL_PATH: &str = "scripts/addons_core/bl_pkg/example_extension/__init__.py";
pub const ORIGINAL_LINES: u32 = 10;
pub const STATUS: &str = "written";

/// Registration state tracked so repeated calls report the same lines the
/// original prints and callers can query whether the package is active.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ExampleExtension {
    pub package: String,
    pub registered: bool,
    pub log: Vec<String>,
}

impl ExampleExtension {
    pub fn new(package: impl Into<String>) -> Self {
        Self { package: package.into(), registered: false, log: Vec::new() }
    }
    /// Mirror of `register()`: prints `Register <package>`.
    pub fn register(&mut self) -> String {
        self.registered = true;
        let line = format!("Register {}", self.package);
        self.log.push(line.clone());
        line
    }
    /// Mirror of `unregister()`: prints `UnRegister <package>` (note the
    /// capital R, exactly as the original spells it).
    pub fn unregister(&mut self) -> String {
        self.registered = false;
        let line = format!("UnRegister {}", self.package);
        self.log.push(line.clone());
        line
    }
}

/// Free-function forms matching the module-level originals; the package
/// name is the `__package__` stand-in supplied by the caller.
pub fn register(package: &str) -> String { format!("Register {package}") }
pub fn unregister(package: &str) -> String { format!("UnRegister {package}") }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn register_unregister_lines() {
        let mut ext = ExampleExtension::new("example_extension");
        assert_eq!(ext.register(), "Register example_extension");
        assert!(ext.registered);
        assert_eq!(ext.unregister(), "UnRegister example_extension");
        assert!(!ext.registered);
        assert_eq!(register("pkg"), "Register pkg");
        assert_eq!(unregister("pkg"), "UnRegister pkg");
    }
}

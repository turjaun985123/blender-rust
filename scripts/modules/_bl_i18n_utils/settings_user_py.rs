//! User settings override stub: imports `os` and the sibling `settings`
//! module so a user copy can override values; defines nothing itself.
pub const ORIGINAL_PATH: &str = "scripts/modules/_bl_i18n_utils/settings_user.py";
pub const ORIGINAL_LINES: u32 = 7;
pub const STATUS: &str = "written";
pub const IMPORTS: &[&str] = &["os", "settings"];
/// Overrides applied by this file (none in the shipped template).
pub const OVERRIDES: &[(&str, &str)] = &[];
pub fn apply_overrides<'a>(defaults: &[(&'a str, &'a str)]) -> Vec<(&'a str, &'a str)> {
    let mut out: Vec<(&str, &str)> = defaults.to_vec();
    for (k, v) in OVERRIDES {
        if let Some(slot) = out.iter_mut().find(|(dk, _)| dk == k) { slot.1 = v; }
        else { out.push((k, v)); }
    }
    out
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn no_overrides() { assert_eq!(apply_overrides(&[("A","1")]), vec![("A","1")]); } }

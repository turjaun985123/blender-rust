//! Extend existing File menu with save-homefile item.
//! Example/tool logic over plain Rust stand-ins; named omissions in STATUS are not executed here.
pub const ORIGINAL_PATH: &str = "doc/python_api/examples/bpy.types.Menu.2.py";
pub const ORIGINAL_LINES: u32 = 18;
pub const STATUS: &str = "written-partial: bpy TOPBAR_MT_file append (menu_draw layout over stand-ins)";
pub const TARGET_MENU:&str="TOPBAR_MT_file";
pub fn menu_draw()->Vec<&'static str>{ vec!["operator: wm.save_homefile"] }
pub fn registration()->Vec<&'static str>{ vec!["TOPBAR_MT_file.append(menu_draw)"] }
#[cfg(test)] mod tests{ use super::*;
    #[test] fn extends(){ assert_eq!(menu_draw(),vec!["operator: wm.save_homefile"]); } }

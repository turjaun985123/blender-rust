//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_blender.hh` (commit 7d892b4e).
//! Blender globals lifecycle: Main, user preferences, atexit hooks.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_blender.hh";
pub const ORIGINAL_LINES: u32 = 60;
pub const STATUS: &str = "written-partial: globals (G.main/G.userdef) are thread-local stand-ins; UserDef reduced to identity fields";

use std::cell::RefCell;
/// Main data-base stand-in.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Main { pub filepath: String }
/// User preferences stand-in (DNA `UserDef` reduced to identity).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UserDef { pub app_template: String, pub version: i32 }
struct Globals {
    main: Option<Main>,
    userdef: Option<UserDef>,
    userdef_app_template: Option<UserDef>,
    crash_path: String,
    atexit: Vec<(fn(usize), usize)>,
}
thread_local! {
    static GLOBALS: RefCell<Globals> = const { RefCell::new(Globals {
        main: None, userdef: None, userdef_app_template: None,
        crash_path: String::new(), atexit: Vec::new(),
    }) };
}
pub fn bke_blender_free() { bke_blender_globals_clear(); }
pub fn bke_blender_globals_init() {
    GLOBALS.with(|g| {
        let mut g = g.borrow_mut();
        g.main = Some(Main::default());
        g.userdef = Some(UserDef::default());
    });
}
pub fn bke_blender_globals_clear() {
    GLOBALS.with(|g| {
        let mut g = g.borrow_mut();
        g.main = None; g.userdef = None; g.userdef_app_template = None; g.atexit.clear();
    });
}
pub fn bke_blender_globals_main_replace(bmain: Option<Main>) {
    GLOBALS.with(|g| g.borrow_mut().main = bmain);
}
/// Swap the global Main, returning the previous one.
pub fn bke_blender_globals_main_swap(new_gmain: Option<Main>) -> Option<Main> {
    GLOBALS.with(|g| std::mem::replace(&mut g.borrow_mut().main, new_gmain))
}
pub fn bke_blender_globals_crash_path_get() -> String {
    GLOBALS.with(|g| g.borrow().crash_path.clone())
}
pub fn bke_blender_globals_crash_path_set(path: impl Into<String>) {
    GLOBALS.with(|g| g.borrow_mut().crash_path = path.into());
}
pub fn bke_blender_userdef_data_swap(userdef_a: &mut UserDef, userdef_b: &mut UserDef) {
    std::mem::swap(userdef_a, userdef_b);
}
pub fn bke_blender_userdef_data_set(userdef: UserDef) {
    GLOBALS.with(|g| g.borrow_mut().userdef = Some(userdef));
}
pub fn bke_blender_userdef_data_set_and_free(userdef: UserDef) {
    bke_blender_userdef_data_set(userdef);
}
pub fn bke_blender_userdef_app_template_data_swap(userdef_a: &mut UserDef, userdef_b: &mut UserDef) {
    std::mem::swap(userdef_a, userdef_b);
}
pub fn bke_blender_userdef_app_template_data_set(userdef: UserDef) {
    GLOBALS.with(|g| g.borrow_mut().userdef_app_template = Some(userdef));
}
pub fn bke_blender_userdef_app_template_data_set_and_free(userdef: UserDef) {
    bke_blender_userdef_app_template_data_set(userdef);
}
pub fn bke_blender_userdef_data_free(_userdef: UserDef, _clear_fonts: bool) {}
/// Register an exit hook with an opaque user-data token (upstream
/// `void (*)(void*)` + `void*`).
pub fn bke_blender_atexit_register(func: fn(usize), user_data: usize) {
    GLOBALS.with(|g| g.borrow_mut().atexit.push((func, user_data)));
}
pub fn bke_blender_atexit_unregister(func: fn(usize), user_data: usize) {
    GLOBALS.with(|g| g.borrow_mut().atexit.retain(|&(f, d)| !(f as usize == func as usize && d == user_data)));
}
/// Run registered exit hooks in reverse registration order.
pub fn bke_blender_atexit() {
    let hooks = GLOBALS.with(|g| std::mem::take(&mut g.borrow_mut().atexit));
    for (func, data) in hooks.into_iter().rev() { func(data); }
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};
    static CALLS: AtomicUsize = AtomicUsize::new(0);
    fn hook(data: usize) { CALLS.fetch_add(data, Ordering::SeqCst); }
    #[test]
    fn globals_lifecycle() {
        bke_blender_globals_init();
        let old = bke_blender_globals_main_swap(Some(Main { filepath: "a.blend".into() }));
        assert_eq!(old, Some(Main::default()));
        bke_blender_atexit_register(hook, 3);
        bke_blender_atexit();
        assert_eq!(CALLS.load(Ordering::SeqCst), 3);
        bke_blender_free();
        assert_eq!(bke_blender_globals_main_swap(None), None);
    }
}

//! Generic callback / user-data helpers (stand-in port).
//! Ownership replaces manual allocation: freeing drops the record after
//! running its cleanup hook; stealing moves the payload out and leaves a
//! no-op behind, mirroring the original semantics.
pub const ORIGINAL_PATH: &str = "source/blender/windowmanager/intern/wm_utils.cc";
pub const ORIGINAL_LINES: u32 = 56;
pub const STATUS: &str = "written";

/// A callback with owned user data and an optional cleanup hook.
pub struct WmGenericCallback<T> {
    pub exec: fn(&mut T),
    pub user_data: Option<T>,
    pub free_user_data: Option<fn(T)>,
}
impl<T> WmGenericCallback<T> {
    pub fn new(exec: fn(&mut T), user_data: T) -> Self {
        Self { exec, user_data: Some(user_data), free_user_data: None }
    }
    pub fn run(&mut self) { if let Some(d) = &mut self.user_data { (self.exec)(d); } }
}
fn do_nothing<T>(_data: &mut T) {}

/// Free a callback: run its cleanup hook on the user data, then drop it.
pub fn wm_generic_callback_free<T>(mut callback: WmGenericCallback<T>) {
    if let (Some(free), Some(data)) = (callback.free_user_data.take(), callback.user_data.take()) {
        free(data);
    }
}
/// Steal a callback: return an owned copy of the payload while the source
/// is neutered to a no-op with no data and no cleanup hook.
pub fn wm_generic_callback_steal<T>(callback: &mut WmGenericCallback<T>) -> WmGenericCallback<T> {
    let stolen = WmGenericCallback {
        exec: callback.exec,
        user_data: callback.user_data.take(),
        free_user_data: callback.free_user_data.take(),
    };
    callback.exec = do_nothing;
    stolen
}
/// User data with an optional free function.
pub struct WmGenericUserData<T> { pub data: Option<T>, pub free_fn: Option<fn(T)> }
/// Free user data only when both data and a free function are present.
pub fn wm_generic_user_data_free<T>(mut userdata: WmGenericUserData<T>) {
    if let (Some(free), Some(data)) = (userdata.free_fn.take(), userdata.data.take()) { free(data); }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn steal_neuters_source() {
        let mut cb = WmGenericCallback::new(|d: &mut i32| *d += 1, 41);
        let mut stolen = wm_generic_callback_steal(&mut cb);
        assert!(cb.user_data.is_none() && cb.free_user_data.is_none());
        cb.run(); stolen.run();
        assert_eq!(stolen.user_data, Some(42));
        wm_generic_callback_free(stolen);
        wm_generic_user_data_free(WmGenericUserData { data: Some(1), free_fn: None });
    }
}

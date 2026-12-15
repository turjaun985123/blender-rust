//! Rust port of upstream Blender file `source/blender/functions/FN_user_data.hh`.
//! Arbitrary user data passed into function evaluation, with thread-local extension.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

pub const ORIGINAL_PATH: &str = "source/blender/functions/FN_user_data.hh";
pub const ORIGINAL_LINES: u32 = 42;
pub const STATUS: &str = "written";

use std::any::Any;

/// Thread-local extension of [`UserData`]. Passing it explicitly avoids a
/// thread-local lookup inside every nested lazy-function.
pub trait LocalUserData: Any {
    fn as_any(&self) -> &dyn Any;
    fn as_any_mut(&mut self) -> &mut dyn Any;
}

/// Arbitrary data a caller hands to a function; concrete types are
/// recovered by downcasting, which is the type-safe replacement for an
/// untyped pointer.
pub trait UserData: Any {
    /// Thread-local companion data for the current thread. The default
    /// provides none, matching the upstream base implementation.
    fn get_local(&self) -> Option<Box<dyn LocalUserData>> { None }
    fn as_any(&self) -> &dyn Any;
    fn as_any_mut(&mut self) -> &mut dyn Any;
}

/// Convenience downcast helper for consumers of [`UserData`].
pub fn downcast_ref<T: 'static>(data: &dyn UserData) -> Option<&T> {
    data.as_any().downcast_ref::<T>()
}
pub fn downcast_local_ref<T: 'static>(data: &dyn LocalUserData) -> Option<&T> {
    data.as_any().downcast_ref::<T>()
}

#[cfg(test)]
mod tests {
    use super::*;
    struct Settings { scale: f32 }
    struct Scratch { hits: u32 }
    impl LocalUserData for Scratch {
        fn as_any(&self) -> &dyn Any { self }
        fn as_any_mut(&mut self) -> &mut dyn Any { self }
    }
    impl UserData for Settings {
        fn get_local(&self) -> Option<Box<dyn LocalUserData>> { Some(Box::new(Scratch { hits: 0 })) }
        fn as_any(&self) -> &dyn Any { self }
        fn as_any_mut(&mut self) -> &mut dyn Any { self }
    }
    struct Bare;
    impl UserData for Bare {
        fn as_any(&self) -> &dyn Any { self }
        fn as_any_mut(&mut self) -> &mut dyn Any { self }
    }
    #[test]
    fn local_data_and_downcast() {
        let settings = Settings { scale: 2.0 };
        assert_eq!(downcast_ref::<Settings>(&settings).unwrap().scale, 2.0);
        let local = settings.get_local().unwrap();
        assert_eq!(downcast_local_ref::<Scratch>(&*local).unwrap().hits, 0);
        assert!(Bare.get_local().is_none());
    }
}

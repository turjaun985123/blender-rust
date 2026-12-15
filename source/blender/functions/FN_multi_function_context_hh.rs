//! Call context passed along with every multi-function invocation.
//! It currently carries only optional user data, existing so debug info,
//! reusable buffers or cached data can travel down the call stack later
//! without changing every signature. A builder assembles the context.

use std::any::Any;
use std::sync::Arc;

pub const ORIGINAL_PATH: &str = "source/blender/functions/FN_multi_function_context.hh";
pub const ORIGINAL_LINES: u32 = 58;
pub const STATUS: &str = "written";

/// Stand-in for the user-data base type from the user-data header.
pub trait UserData: Send + Sync {
    fn debug_name(&self) -> &str { "user-data" }
    fn as_any(&self) -> &dyn Any;
}

/// Context handed to a multi-function call. Upstream it holds a raw
/// user-data pointer copied out of the builder; here the payload is
/// shared-owned so the context clones freely into nested calls.
#[derive(Clone, Default)]
pub struct Context {
    user_data: Option<Arc<dyn UserData>>,
}

impl Context {
    pub fn from_builder(builder: &ContextBuilder) -> Self { builder.context.clone() }
    pub fn user_data(&self) -> Option<&Arc<dyn UserData>> { self.user_data.as_ref() }
    pub fn user_data_as<T: UserData + 'static>(&self) -> Option<&T> {
        self.user_data.as_ref()?.as_any().downcast_ref::<T>()
    }
    pub fn has_user_data(&self) -> bool { self.user_data.is_some() }
}

impl std::fmt::Debug for Context {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Context")
            .field("user_data", &self.user_data.as_ref().map(|d| d.debug_name()))
            .finish()
    }
}

/// Builder for [`Context`]; state is copied out on build, as upstream.
#[derive(Default)]
pub struct ContextBuilder { context: Context }

impl ContextBuilder {
    pub fn new() -> Self { Self::default() }
    pub fn user_data(&mut self, user_data: Arc<dyn UserData>) -> &mut Self {
        self.context.user_data = Some(user_data);
        self
    }
    pub fn clear_user_data(&mut self) -> &mut Self {
        self.context.user_data = None;
        self
    }
    pub fn build(&self) -> Context { Context::from_builder(self) }
}

#[cfg(test)]
mod tests {
    use super::*;
    struct Payload(i32);
    impl UserData for Payload {
        fn debug_name(&self) -> &str { "payload" }
        fn as_any(&self) -> &dyn Any { self }
    }
    #[test]
    fn builder_attaches_user_data() {
        assert!(!ContextBuilder::new().build().has_user_data());
        let mut builder = ContextBuilder::new();
        builder.user_data(Arc::new(Payload(7)));
        let context = builder.build();
        assert_eq!(context.user_data_as::<Payload>().map(|p| p.0), Some(7));
        assert!(builder.build().has_user_data());
        builder.clear_user_data();
        assert!(!builder.build().has_user_data());
    }
}

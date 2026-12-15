//! Rust port of upstream `extern/gmock/include/gmock/gmock-actions.h` (Blender extern, third-party).
//! Third-party license: BSD-3-Clause (Google Inc., GoogleMock; see extern/gmock/LICENSE); CMake file GPL-2.0-or-later (Blender Foundation)
//! Original C/C++ body not copied verbatim; public surface and
//! substantive logic re-expressed in safe Rust.
pub const ORIGINAL_PATH: &str = "extern/gmock/include/gmock/gmock-actions.h";
pub const ORIGINAL_LINES: u32 = 2321;
pub const STATUS: &str = "written-partial: unported C body: template ActionInterface/ActionAdapter/PolymorphicAction instantiation machinery, OnceAction move semantics, generated arity overloads";

use std::sync::{Arc, Mutex};
/// BuiltInDefaultValue: default-constructed value for return types.
pub fn built_in_default_value<T: Default>() -> T { T::default() }
pub fn negation(v: bool) -> bool { !v }
pub fn conjunction(a: bool, b: bool) -> bool { a && b }
pub fn disjunction(a: bool, b: bool) -> bool { a || b }
/// ActionInterface<F>: Perform(args) -> result. Here F = FnMut(&[A]) -> R.
pub trait ActionInterface<A, R>: Send {
    fn perform(&mut self, args: &[A]) -> R;
}
pub struct Action<A, R> { inner: Arc<Mutex<dyn ActionInterface<A, R>>> }
impl<A, R> Clone for Action<A, R> {
    fn clone(&self) -> Self { Self { inner: Arc::clone(&self.inner) } }
}
impl<A, R> Action<A, R> {
    pub fn new<I: ActionInterface<A, R> + 'static>(impl_: I) -> Self {
        Self { inner: Arc::new(Mutex::new(impl_)) }
    }
    pub fn perform(&self, args: &[A]) -> R {
        self.inner.lock().map(|mut g| g.perform(args))
            .unwrap_or_else(|_| panic!("action mutex poisoned"))
    }
    pub fn is_null(&self) -> bool { false }
}
/// ReturnAction / Return(x): always returns a copy of the stored value.
pub struct ReturnAction<R: Clone> { pub value: R }
impl<A, R: Clone + Send> ActionInterface<A, R> for ReturnAction<R> {
    fn perform(&mut self, _args: &[A]) -> R { self.value.clone() }
}
pub fn return_action<R: Clone + Send + 'static>(value: R) -> Action<(), R> {
    Action::new(ReturnAction { value })
}
pub struct ReturnNullAction;
impl<A, R: Default + Send> ActionInterface<A, R> for ReturnNullAction {
    fn perform(&mut self, _args: &[A]) -> R { R::default() }
}
pub struct ReturnVoidAction;
impl<A> ActionInterface<A, ()> for ReturnVoidAction {
    fn perform(&mut self, _args: &[A]) {}
}
/// ByMoveWrapper / Return(ByMove(x)): value moved out on first call.
pub struct ByMoveWrapper<R> { value: Option<R> }
impl<R> ByMoveWrapper<R> {
    pub fn new(value: R) -> Self { Self { value: Some(value) } }
    pub fn take(&mut self) -> R { self.value.take().expect("ByMove value already moved") }
}
impl<A, R: Send> ActionInterface<A, R> for ByMoveWrapper<R> {
    fn perform(&mut self, _args: &[A]) -> R { self.take() }
}
/// ValueProducer / FixedValueProducer / FactoryValueProducer (ReturnRef etc).
pub trait ValueProducer<R> { fn produce(&self) -> R; }
pub struct FixedValueProducer<R: Clone> { pub value: R }
impl<R: Clone> ValueProducer<R> for FixedValueProducer<R> {
    fn produce(&self) -> R { self.value.clone() }
}
pub struct FactoryValueProducer<F, R> { pub factory: F, pub marker: std::marker::PhantomData<R> }
impl<F: Fn() -> R, R> ValueProducer<R> for FactoryValueProducer<F, R> {
    fn produce(&self) -> R { (self.factory)() }
}
/// IgnoreArgs / IgnoreIncomingArguments: adapt action ignoring arguments.
pub struct IgnoreArgs<A, R> { pub inner: Action<(), R>, pub marker: std::marker::PhantomData<A> }
impl<A: Send, R: Send> ActionInterface<A, R> for IgnoreArgs<A, R> {
    fn perform(&mut self, _args: &[A]) -> R { self.inner.perform(&[]) }
}
/// StdFunctionAdaptor: wrap a callable as an action.
pub struct StdFunctionAdaptor<F> { pub func: F }
impl<A, R, F: FnMut(&[A]) -> R + Send> ActionInterface<A, R> for StdFunctionAdaptor<F> {
    fn perform(&mut self, args: &[A]) -> R { (self.func)(args) }
}
/// OnceAction: performable at most once (WillOnce semantics).
pub struct OnceAction<A, R> { inner: Option<Action<A, R>> }
impl<A, R> OnceAction<A, R> {
    pub fn new(action: Action<A, R>) -> Self { Self { inner: Some(action) } }
    pub fn perform(&mut self, args: &[A]) -> R {
        self.inner.take().expect("OnceAction performed twice").perform(args)
    }
    pub fn is_consumed(&self) -> bool { self.inner.is_none() }
}
/// DefaultValue<T>: user-registered default, else BuiltInDefaultValue.
#[derive(Default)]
pub struct DefaultValue<R: Clone> { registered: Option<R> }
impl<R: Clone + Default> DefaultValue<R> {
    pub fn set(&mut self, value: R) { self.registered = Some(value); }
    pub fn get(&self) -> R { self.registered.clone().unwrap_or_default() }
    pub fn is_set(&self) -> bool { self.registered.is_some() }
}
/// ActionAdapter: convert result type via From.
pub struct ActionAdapter<A, R, S> { pub inner: Action<A, R>, pub marker: std::marker::PhantomData<S> }
impl<A: Send, R: Send, S: From<R> + Send> ActionInterface<A, S> for ActionAdapter<A, R, S> {
    fn perform(&mut self, args: &[A]) -> S { S::from(self.inner.perform(args)) }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn actions() {
        assert_eq!(return_action(42).perform(&[]), 42);
        let mut once = OnceAction::new(return_action(7));
        assert_eq!(once.perform(&[]), 7);
        assert!(once.is_consumed());
        let mut dv = DefaultValue::<i32>::default();
        assert_eq!(dv.get(), 0); dv.set(3); assert_eq!(dv.get(), 3);
        let mut by_move = ByMoveWrapper::new(String::from("x"));
        assert_eq!(ActionInterface::<(), String>::perform(&mut by_move, &[]), "x");
        let prod = FixedValueProducer { value: 9 };
        assert_eq!(prod.produce(), 9);
    }
}

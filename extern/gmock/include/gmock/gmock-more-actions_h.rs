//! Rust port of upstream Blender file
//! `extern/gmock/include/gmock/gmock-more-actions.h`
//! (GoogleMock, third-party; Google Inc., BSD-3-Clause).
//!
//! Upstream commit: 7d892b4e. Most of the original is preprocessor
//! plumbing for `ACTION` / `ACTION_P` / `ACTION_TEMPLATE` (declaring
//! value/template parameter lists of arity 0..=10) plus the
//! `InvokeArgument<N>` action. Rust generics/closures subsume the
//! plumbing; this port implements the action semantics: named actions
//! with captured parameters, and `InvokeArgument`.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str =
    "extern/gmock/include/gmock/gmock-more-actions.h";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 659;
/// Conversion status of this file.
pub const STATUS: &str =
    "written-partial: ACTION_TEMPLATE C++ template-parameter macro plumbing unported (Rust generics instead)";

/// Maximum value-parameter arity the `ACTION_Pn` macros support.
pub const MAX_ACTION_VALUE_PARAMS: usize = 10;
/// Maximum template-parameter arity `ACTION_TEMPLATE` supports.
pub const MAX_ACTION_TEMPLATE_PARAMS: usize = 10;

/// A mock action: callable with the mock function's arguments.
/// (`Action<F>` itself lives in gmock-actions.h; this is the minimal
/// contract the actions defined here need.)
pub trait MockAction<Args> {
    type Output;
    fn perform(&self, args: Args) -> Self::Output;
}
impl<F, Args, R> MockAction<Args> for F
where
    F: Fn(Args) -> R,
{
    type Output = R;
    fn perform(&self, args: Args) -> R {
        self(args)
    }
}

/// An `ACTION_P`-style action: a body plus captured value parameters,
/// stored by value (wrap in `Rc`/`Arc` for reference semantics, the
/// analogue of `std::ref` in the original's notes).
pub struct ParameterizedAction<P, F> {
    pub params: P,
    pub body: F,
}
impl<P, F> ParameterizedAction<P, F> {
    pub fn new(params: P, body: F) -> Self {
        Self { params, body }
    }
}
impl<P, F, Args, R> MockAction<Args> for ParameterizedAction<P, F>
where
    F: Fn(&P, Args) -> R,
{
    type Output = R;
    fn perform(&self, args: Args) -> R {
        (self.body)(&self.params, args)
    }
}

/// `internal::InvokeArgument(f, args...)`: call `f` with `args`.
pub fn invoke_argument<F, R>(f: F) -> R
where
    F: FnOnce() -> R,
{
    f()
}

/// `InvokeArgumentAction<index, Params...>`: when performed with the
/// mock function's arguments, invokes the `index`-th argument (which
/// must be callable) with the captured parameters. Rust tuples are not
/// indexable generically, so the index is realised by the
/// `invoke_argument_n!` constructors below plus this generic core over
/// an extracted callable.
pub struct InvokeArgumentAction<P> {
    pub params: P,
}
impl<P> InvokeArgumentAction<P> {
    pub fn new(params: P) -> Self {
        Self { params }
    }
    /// Perform with the already-extracted callable argument.
    pub fn perform_with<F, R>(&self, callable: F) -> R
    where
        F: FnOnce(&P) -> R,
    {
        callable(&self.params)
    }
}

/// Concrete extractors for `InvokeArgument<N>` over small tuples.
pub fn invoke_argument_0<F, P, R, Rest>(
    args: (F, Rest),
    action: &InvokeArgumentAction<P>,
    call: impl FnOnce(F, &P) -> R,
) -> R {
    call(args.0, &action.params)
}
pub fn invoke_argument_1<F, P, R, A>(
    args: (A, F),
    action: &InvokeArgumentAction<P>,
    call: impl FnOnce(F, &P) -> R,
) -> R {
    call(args.1, &action.params)
}
pub fn invoke_argument_1_of3<F, P, R, A, B>(
    args: (A, F, B),
    action: &InvokeArgumentAction<P>,
    call: impl FnOnce(F, &P) -> R,
) -> R {
    call(args.1, &action.params)
}
pub fn invoke_argument_2_of3<F, P, R, A, B>(
    args: (A, B, F),
    action: &InvokeArgumentAction<P>,
    call: impl FnOnce(F, &P) -> R,
) -> R {
    call(args.2, &action.params)
}

/// `ACTION(Name) { body }` analogue: defines a unit action type whose
/// `perform` runs `body` with the argument tuple bound as `$args`.
/// `ACTION_P(Name, param)` captures one value parameter.
#[macro_export]
macro_rules! gmock_action {
    ($name:ident, |$args:pat| $body:expr) => {
        #[derive(Clone, Copy, Debug, Default)]
        pub struct $name;
        impl<Args> $crate::MockAction<Args> for $name
        where
            Args: Copy,
        {
            type Output = ();
            fn perform(&self, $args: Args) {
                let _ = $body;
            }
        }
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parameterized_action_captures_by_value() {
        let action = ParameterizedAction::new(10, |p: &i32, a: i32| p + a);
        assert_eq!(action.perform(5), 15);
    }
    #[test]
    fn invoke_argument_calls_nth_argument() {
        // Mock fn takes (int, callback); InvokeArgument<1>(42) calls it.
        let action = InvokeArgumentAction::new(42);
        let seen = std::cell::Cell::new(0);
        let cb = |v: i32| seen.set(v);
        invoke_argument_1((7, cb), &action, |f, p: &i32| f(*p));
        assert_eq!(seen.get(), 42);
        assert_eq!(invoke_argument(|| 3), 3);
    }
}

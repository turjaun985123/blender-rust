//! Rust port of upstream Blender file `source/blender/blenlib/BLI_devirtualize_parameters.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_devirtualize_parameters.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 169;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

//! Call a function with devirtualized parameters: each devirtualizer
//! either calls the continuation with a concrete parameter (span, single
//! value, ...) and returns its result, or declines and returns `None`
//! (upstream: `false`). Nesting devirtualizers gives the exponential
//! specialization trade-off described upstream, for 0..=7 parameters.
//!
//! Omission: Rust closures cannot be generic over the parameter type the
//! way C++ lambdas are, so [`Devirtualizer::Param`] is an associated type
//! fixed per devirtualizer instead of varying per call.

/// A parameter devirtualizer.
pub trait Devirtualizer {
    type Param;
    /// Call `f` with the devirtualized parameter, or return `None`
    /// without calling it when devirtualization is not possible.
    fn devirtualize<R>(&self, f: impl FnOnce(Self::Param) -> R) -> Option<R>;
}

/// Pass-through devirtualizer for parameters that should not be
/// devirtualized (`BasicDevirtualizer`).
#[derive(Clone, Copy, Debug)]
pub struct BasicDevirtualizer<T> {
    pub value: T,
}
impl<T: Clone> Devirtualizer for BasicDevirtualizer<T> {
    type Param = T;
    fn devirtualize<R>(&self, f: impl FnOnce(T) -> R) -> Option<R> {
        Some(f(self.value.clone()))
    }
}

/// Devirtualizer that always declines (useful as a fallback marker).
#[derive(Clone, Copy, Debug, Default)]
pub struct NeverDevirtualizer<T>(pub std::marker::PhantomData<T>);
impl<T> Devirtualizer for NeverDevirtualizer<T> {
    type Param = T;
    fn devirtualize<R>(&self, _f: impl FnOnce(T) -> R) -> Option<R> {
        None
    }
}

/// Devirtualizer over an `Option`: present value devirtualizes, `None`
/// declines. Models e.g. "span if backed by an array, else fail".
#[derive(Clone, Copy, Debug)]
pub struct OptionDevirtualizer<T>(pub Option<T>);
impl<T: Clone> Devirtualizer for OptionDevirtualizer<T> {
    type Param = T;
    fn devirtualize<R>(&self, f: impl FnOnce(T) -> R) -> Option<R> {
        self.0.clone().map(f)
    }
}

/// Tuples of devirtualizers that can drive a call
/// (`call_with_devirtualized_parameters`).
pub trait CallWithDevirtualized<F> {
    /// Returns true when `f` was called with all parameters devirtualized.
    fn call_with(&self, f: F) -> bool;
}

impl<F: FnOnce()> CallWithDevirtualized<F> for () {
    fn call_with(&self, f: F) -> bool {
        f();
        true
    }
}

// Explicit per-arity impls follow (upstream also writes them out).

macro_rules! arity1 {
    () => {
        impl<D0, P0, F> CallWithDevirtualized<F> for (D0,)
        where
            D0: Devirtualizer<Param = P0>,
            F: FnOnce(P0),
        {
            fn call_with(&self, f: F) -> bool {
                self.0.devirtualize(|p0| f(p0)).is_some()
            }
        }
    };
}
arity1!();

macro_rules! arity2 {
    () => {
        impl<D0, D1, P0, P1, F> CallWithDevirtualized<F> for (D0, D1)
        where
            D0: Devirtualizer<Param = P0>,
            D1: Devirtualizer<Param = P1>,
            F: FnOnce(P0, P1),
        {
            fn call_with(&self, f: F) -> bool {
                let mut f = Some(f);
                self.0
                    .devirtualize(|p0| {
                        self.1.devirtualize(|p1| f.take().unwrap()(p0, p1)).is_some()
                    })
                    .unwrap_or(false)
            }
        }
    };
}
arity2!();

macro_rules! arity3 {
    () => {
        impl<D0, D1, D2, P0, P1, P2, F> CallWithDevirtualized<F> for (D0, D1, D2)
        where
            D0: Devirtualizer<Param = P0>,
            D1: Devirtualizer<Param = P1>,
            D2: Devirtualizer<Param = P2>,
            F: FnOnce(P0, P1, P2),
        {
            fn call_with(&self, f: F) -> bool {
                let mut f = Some(f);
                self.0
                    .devirtualize(|p0| {
                        self.1
                            .devirtualize(|p1| {
                                self.2.devirtualize(|p2| f.take().unwrap()(p0, p1, p2)).is_some()
                            })
                            .unwrap_or(false)
                    })
                    .unwrap_or(false)
            }
        }
    };
}
arity3!();

macro_rules! arity4 {
    () => {
        impl<D0, D1, D2, D3, P0, P1, P2, P3, F> CallWithDevirtualized<F> for (D0, D1, D2, D3)
        where
            D0: Devirtualizer<Param = P0>,
            D1: Devirtualizer<Param = P1>,
            D2: Devirtualizer<Param = P2>,
            D3: Devirtualizer<Param = P3>,
            F: FnOnce(P0, P1, P2, P3),
        {
            fn call_with(&self, f: F) -> bool {
                let mut f = Some(f);
                self.0
                    .devirtualize(|p0| {
                        self.1
                            .devirtualize(|p1| {
                                self.2
                                    .devirtualize(|p2| {
                                        self.3
                                            .devirtualize(|p3| f.take().unwrap()(p0, p1, p2, p3))
                                            .is_some()
                                    })
                                    .unwrap_or(false)
                            })
                            .unwrap_or(false)
                    })
                    .unwrap_or(false)
            }
        }
    };
}
arity4!();

// Arities 5..=7 follow the same nesting; written out like upstream.
impl<D0, D1, D2, D3, D4, P0, P1, P2, P3, P4, F> CallWithDevirtualized<F>
    for (D0, D1, D2, D3, D4)
where
    D0: Devirtualizer<Param = P0>,
    D1: Devirtualizer<Param = P1>,
    D2: Devirtualizer<Param = P2>,
    D3: Devirtualizer<Param = P3>,
    D4: Devirtualizer<Param = P4>,
    F: FnOnce(P0, P1, P2, P3, P4),
{
    fn call_with(&self, f: F) -> bool {
        let mut f = Some(f);
        self.0
            .devirtualize(|p0| {
                self.1
                    .devirtualize(|p1| {
                        self.2
                            .devirtualize(|p2| {
                                self.3
                                    .devirtualize(|p3| {
                                        self.4
                                            .devirtualize(|p4| {
                                                f.take().unwrap()(p0, p1, p2, p3, p4)
                                            })
                                            .is_some()
                                    })
                                    .unwrap_or(false)
                            })
                            .unwrap_or(false)
                    })
                    .unwrap_or(false)
            })
            .unwrap_or(false)
    }
}

impl<D0, D1, D2, D3, D4, D5, P0, P1, P2, P3, P4, P5, F> CallWithDevirtualized<F>
    for (D0, D1, D2, D3, D4, D5)
where
    D0: Devirtualizer<Param = P0>,
    D1: Devirtualizer<Param = P1>,
    D2: Devirtualizer<Param = P2>,
    D3: Devirtualizer<Param = P3>,
    D4: Devirtualizer<Param = P4>,
    D5: Devirtualizer<Param = P5>,
    F: FnOnce(P0, P1, P2, P3, P4, P5),
{
    fn call_with(&self, f: F) -> bool {
        let mut f = Some(f);
        self.0
            .devirtualize(|p0| {
                self.1
                    .devirtualize(|p1| {
                        self.2
                            .devirtualize(|p2| {
                                self.3
                                    .devirtualize(|p3| {
                                        self.4
                                            .devirtualize(|p4| {
                                                self.5
                                                    .devirtualize(|p5| {
                                                        f.take().unwrap()(p0, p1, p2, p3, p4, p5)
                                                    })
                                                    .is_some()
                                            })
                                            .unwrap_or(false)
                                    })
                                    .unwrap_or(false)
                            })
                            .unwrap_or(false)
                    })
                    .unwrap_or(false)
            })
            .unwrap_or(false)
    }
}

impl<D0, D1, D2, D3, D4, D5, D6, P0, P1, P2, P3, P4, P5, P6, F> CallWithDevirtualized<F>
    for (D0, D1, D2, D3, D4, D5, D6)
where
    D0: Devirtualizer<Param = P0>,
    D1: Devirtualizer<Param = P1>,
    D2: Devirtualizer<Param = P2>,
    D3: Devirtualizer<Param = P3>,
    D4: Devirtualizer<Param = P4>,
    D5: Devirtualizer<Param = P5>,
    D6: Devirtualizer<Param = P6>,
    F: FnOnce(P0, P1, P2, P3, P4, P5, P6),
{
    fn call_with(&self, f: F) -> bool {
        let mut f = Some(f);
        self.0
            .devirtualize(|p0| {
                self.1
                    .devirtualize(|p1| {
                        self.2
                            .devirtualize(|p2| {
                                self.3
                                    .devirtualize(|p3| {
                                        self.4
                                            .devirtualize(|p4| {
                                                self.5
                                                    .devirtualize(|p5| {
                                                        self.6
                                                            .devirtualize(|p6| {
                                                                f.take().unwrap()(
                                                                    p0, p1, p2, p3, p4, p5, p6,
                                                                )
                                                            })
                                                            .is_some()
                                                    })
                                                    .unwrap_or(false)
                                            })
                                            .unwrap_or(false)
                                    })
                                    .unwrap_or(false)
                            })
                            .unwrap_or(false)
                    })
                    .unwrap_or(false)
            })
            .unwrap_or(false)
    }
}

/// Free-function form (`call_with_devirtualized_parameters`).
pub fn call_with_devirtualized_parameters<D, F>(devis: &D, f: F) -> bool
where
    D: CallWithDevirtualized<F>,
{
    devis.call_with(f)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn basic_and_option() {
        let devis = (BasicDevirtualizer { value: 2 }, OptionDevirtualizer(Some(3)));
        let mut sum = 0;
        assert!(call_with_devirtualized_parameters(&devis, |a, b| sum = a + b));
        assert_eq!(sum, 5);
        let declining = (BasicDevirtualizer { value: 2 }, OptionDevirtualizer::<i32>(None));
        assert!(!call_with_devirtualized_parameters(&declining, |_, _| sum = 99));
        assert_eq!(sum, 5);
    }
    #[test]
    fn zero_and_seven() {
        let mut called = false;
        assert!(call_with_devirtualized_parameters(&(), || called = true));
        assert!(called);
        let b = |v: i32| BasicDevirtualizer { value: v };
        let devis = (b(1), b(2), b(3), b(4), b(5), b(6), b(7));
        let mut total = 0;
        assert!(devis.call_with(|a, c, d, e, f, g, h| total = a + c + d + e + f + g + h));
        assert_eq!(total, 28);
    }
}

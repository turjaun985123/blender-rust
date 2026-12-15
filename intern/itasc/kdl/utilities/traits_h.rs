//! Rust port of upstream Blender file `intern/itasc/kdl/utilities/traits.h`.
//! Upstream commit: 7d892b4e. Traits<T>: valueType/derivType mapping for frames and scalars.
//! Original behaviour reimplemented idiomatically over local
//! stand-in types; no copied upstream code. Written, unverified
//! (write-only program: no build run).

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "intern/itasc/kdl/utilities/traits.h";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 114;
/// Conversion status of this file.
pub const STATUS: &str = "written";
use std::marker::PhantomData;
pub struct Frame;
pub struct Rotation;
pub struct Vector;
pub struct Twist;
pub struct Wrench;
pub struct FrameVel;
pub struct RotationVel;
pub struct VectorVel;
pub struct TwistVel;

/// Generic case: value and derivative types are T itself.
pub trait Traits {
    type Value;
    type Deriv;
}
macro_rules! traits_impl {
    ($t:ty, $v:ty, $d:ty) => {
        impl Traits for $t { type Value = $v; type Deriv = $d; }
    };
}
traits_impl!(Frame, Frame, Twist);
traits_impl!(Twist, Twist, Twist);
traits_impl!(Wrench, Wrench, Wrench);
traits_impl!(Rotation, Rotation, Vector);
traits_impl!(Vector, Vector, Vector);
traits_impl!(f64, f64, f64);
traits_impl!(f32, f32, f32);
traits_impl!(FrameVel, Frame, TwistVel);
traits_impl!(TwistVel, Twist, TwistVel);
traits_impl!(RotationVel, Rotation, VectorVel);
traits_impl!(VectorVel, Vector, VectorVel);
/// Helper to name the derivative type of T.
pub type DerivOf<T> = <T as Traits>::Deriv;
pub type ValueOf<T> = <T as Traits>::Value;
pub fn marker<T: Traits>() -> PhantomData<(ValueOf<T>, DerivOf<T>)> {
    PhantomData }

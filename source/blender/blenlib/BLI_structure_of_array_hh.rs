//! Rust port of upstream Blender file `source/blender/blenlib/BLI_structure_of_array.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_structure_of_array.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 109;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

//! Structure-of-arrays component traits. Omission: C++ type-sequence
//! metaprogramming (`soa_type_sequence_t`/`soa_component_t`) has no direct
//! Rust equivalent; associated `Components` types carry the same information.

/// A trivial type decomposable into SoA components (e.g. `[f32; 3]` -> 3).
pub trait SoaType: Copy {
    const COMPONENT_NUM: usize;
    /// Tuple of component values, in order.
    type Components;
    const IS_HOMOGENEOUS: bool;
    fn to_soa_components(self) -> Self::Components;
    fn from_soa_components(components: Self::Components) -> Self;
}
macro_rules! impl_primitive { ($($t:ty),*) => { $(impl SoaType for $t {
    const COMPONENT_NUM: usize = 1;
    type Components = ($t,);
    const IS_HOMOGENEOUS: bool = true;
    fn to_soa_components(self) -> Self::Components { (self,) }
    fn from_soa_components(c: Self::Components) -> Self { c.0 }
})* } }
impl_primitive!(f32, f64, i32, i64, u32, u64, usize, bool);
impl<T: Copy> SoaType for [T; 2] {
    const COMPONENT_NUM: usize = 2;
    type Components = (T, T);
    const IS_HOMOGENEOUS: bool = true;
    fn to_soa_components(self) -> Self::Components { (self[0], self[1]) }
    fn from_soa_components(c: Self::Components) -> Self { [c.0, c.1] }
}
impl<T: Copy> SoaType for [T; 3] {
    const COMPONENT_NUM: usize = 3;
    type Components = (T, T, T);
    const IS_HOMOGENEOUS: bool = true;
    fn to_soa_components(self) -> Self::Components { (self[0], self[1], self[2]) }
    fn from_soa_components(c: Self::Components) -> Self { [c.0, c.1, c.2] }
}
impl<T: Copy> SoaType for [T; 4] {
    const COMPONENT_NUM: usize = 4;
    type Components = (T, T, T, T);
    const IS_HOMOGENEOUS: bool = true;
    fn to_soa_components(self) -> Self::Components { (self[0], self[1], self[2], self[3]) }
    fn from_soa_components(c: Self::Components) -> Self { [c.0, c.1, c.2, c.3] }
}

pub const fn soa_component_num<T: SoaType>() -> usize { T::COMPONENT_NUM }
pub const fn soa_is_homogeneous<T: SoaType>() -> bool { T::IS_HOMOGENEOUS }
pub fn to_soa_components<T: SoaType>(v: T) -> T::Components { v.to_soa_components() }
pub fn struct_from_soa_components<T: SoaType>(c: T::Components) -> T { T::from_soa_components(c) }
/// Fetch component `I` of a homogeneous array value (upstream `fetch_soa_component`).
pub fn fetch_soa_component<const I: usize, T: Copy, const N: usize>(v: &[T; N]) -> T {
    const { assert!(I < N) }
    v[I]
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn round_trip() {
        assert_eq!(soa_component_num::<[f32; 3]>(), 3);
        assert_eq!(to_soa_components([1.0f32, 2.0, 3.0]), (1.0, 2.0, 3.0));
        assert_eq!(struct_from_soa_components::<[i32; 2]>((4, 5)), [4, 5]);
        assert_eq!(fetch_soa_component::<1, _, _>(&[9, 8]), 8);
        assert!(soa_is_homogeneous::<f64>());
    }
}

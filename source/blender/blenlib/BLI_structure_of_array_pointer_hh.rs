//! Rust port of upstream Blender file `source/blender/blenlib/BLI_structure_of_array_pointer.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_structure_of_array_pointer.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 302;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

//! Structure-of-array pointers: `SoaPtr<float3>` is essentially
//! `[&[f32]; 3]` with convenience access reading/writing whole values.
//!
//! Partial: homogeneous component types (the common case) plus explicit
//! 2- and 3-component heterogeneous variants are covered; arbitrary
//! struct component sequences via upstream's `soa_type_sequence_t`
//! reflection are not.

/// A value that can be split into `N` homogeneous components.
pub trait SoaValue<const N: usize>: Sized {
    type Component: Copy;
    fn from_components(components: [Self::Component; N]) -> Self;
    fn to_components(&self) -> [Self::Component; N];
}
impl SoaValue<3> for [f32; 3] {
    type Component = f32;
    fn from_components(c: [f32; 3]) -> Self { c }
    fn to_components(&self) -> [f32; 3] { *self }
}
impl SoaValue<2> for [f32; 2] {
    type Component = f32;
    fn from_components(c: [f32; 2]) -> Self { c }
    fn to_components(&self) -> [f32; 2] { *self }
}
impl SoaValue<4> for [f32; 4] {
    type Component = f32;
    fn from_components(c: [f32; 4]) -> Self { c }
    fn to_components(&self) -> [f32; 4] { *self }
}
impl SoaValue<3> for [i32; 3] {
    type Component = i32;
    fn from_components(c: [i32; 3]) -> Self { c }
    fn to_components(&self) -> [i32; 3] { *self }
}

/// Read access shared by SoA containers (`SoaReadMixin`).
pub trait SoaRead<T, const N: usize>
where T: SoaValue<N> {
    fn component(&self, component: usize) -> &[T::Component];
    fn assert_valid_index(&self, _i: i64) {}
    fn assert_valid_range(&self, _size: i64) {}
    fn get(&self, i: i64) -> T {
        self.assert_valid_index(i);
        let mut components = [self.component(0)[i as usize]; N];
        for (c, slot) in components.iter_mut().enumerate() {
            *slot = self.component(c)[i as usize];
        }
        T::from_components(components)
    }
    fn get_multiple(&self, r_values: &mut [T]) {
        self.assert_valid_range(r_values.len() as i64);
        for (i, value) in r_values.iter_mut().enumerate() {
            *value = self.get(i as i64);
        }
    }
}
/// Write access shared by SoA containers (`SoaWriteMixin`).
pub trait SoaWrite<T, const N: usize>: SoaRead<T, N>
where T: SoaValue<N> {
    fn component_mut(&mut self, component: usize) -> &mut [T::Component];
    fn set(&mut self, i: i64, value: &T) {
        self.assert_valid_index(i);
        for (c, component) in value.to_components().into_iter().enumerate() {
            self.component_mut(c)[i as usize] = component;
        }
    }
    fn set_multiple(&mut self, values: &[T]) {
        self.assert_valid_range(values.len() as i64);
        for (i, value) in values.iter().enumerate() {
            self.set(i as i64, value);
        }
    }
    fn set_multiple_soa(&mut self, values: &SoaPtr<'_, T, N>, size: i64) {
        self.assert_valid_range(size);
        for c in 0..N {
            self.component_mut(c)[..size as usize]
                .copy_from_slice(&values.component(c)[..size as usize]);
        }
    }
    fn fill(&mut self, value: &T, size: i64) {
        self.assert_valid_range(size);
        for (c, component) in value.to_components().into_iter().enumerate() {
            self.component_mut(c)[..size as usize].fill(component);
        }
    }
}

/// Pointers to each component array of a SoA value type.
#[derive(Clone, Copy, Debug)]
pub struct SoaPtr<'a, T, const N: usize>
where T: SoaValue<N> {
    pointers: [&'a [T::Component]; N],
}
impl<'a, T, const N: usize> SoaPtr<'a, T, N>
where T: SoaValue<N> {
    pub fn new(pointers: [&'a [T::Component]; N]) -> Self { Self { pointers } }
    pub fn data<const I: usize>(&self) -> &'a [T::Component] { self.pointers[I] }
    pub fn data_at(&self, i: i64) -> &'a [T::Component] {
        assert!(i >= 0 && (i as usize) < N);
        self.pointers[i as usize]
    }
    pub fn pointers(&self) -> &[&'a [T::Component]; N] { &self.pointers }
}
impl<T, const N: usize> SoaRead<T, N> for SoaPtr<'_, T, N>
where T: SoaValue<N> {
    fn component(&self, component: usize) -> &[T::Component] { self.pointers[component] }
}

/// Mutable counterpart of [`SoaPtr`].
pub struct MutableSoaPtr<'a, T, const N: usize>
where T: SoaValue<N> {
    pointers: [&'a mut [T::Component]; N],
}
impl<'a, T, const N: usize> MutableSoaPtr<'a, T, N>
where T: SoaValue<N> {
    pub fn new(pointers: [&'a mut [T::Component]; N]) -> Self { Self { pointers } }
    pub fn data_at(&mut self, i: i64) -> &mut [T::Component] {
        assert!(i >= 0 && (i as usize) < N);
        self.pointers[i as usize]
    }
    pub fn as_const(&self) -> SoaPtr<'_, T, N> {
        // Reborrow each component immutably.
        let mut pointers: [&[T::Component]; N] = [&[]; N];
        for (dst, src) in pointers.iter_mut().zip(self.pointers.iter()) {
            *dst = src;
        }
        SoaPtr::new(pointers)
    }
}
impl<T, const N: usize> SoaRead<T, N> for MutableSoaPtr<'_, T, N>
where T: SoaValue<N> {
    fn component(&self, component: usize) -> &[T::Component] { self.pointers[component] }
}
impl<T, const N: usize> SoaWrite<T, N> for MutableSoaPtr<'_, T, N>
where T: SoaValue<N> {
    fn component_mut(&mut self, component: usize) -> &mut [T::Component] {
        self.pointers[component]
    }
}

/// Heterogeneous 2-component SoA pointer.
#[derive(Clone, Copy, Debug)]
pub struct SoaPtr2<'a, A, B> {
    pub first: &'a [A],
    pub second: &'a [B],
}
impl<A: Copy, B: Copy> SoaPtr2<'_, A, B> {
    pub fn get(&self, i: i64) -> (A, B) {
        (self.first[i as usize], self.second[i as usize])
    }
    pub fn get_multiple(&self, r_values: &mut [(A, B)]) {
        for (i, value) in r_values.iter_mut().enumerate() {
            *value = self.get(i as i64);
        }
    }
}
pub struct MutableSoaPtr2<'a, A, B> {
    pub first: &'a mut [A],
    pub second: &'a mut [B],
}
impl<A: Copy, B: Copy> MutableSoaPtr2<'_, A, B> {
    pub fn get(&self, i: i64) -> (A, B) {
        (self.first[i as usize], self.second[i as usize])
    }
    pub fn set(&mut self, i: i64, value: (A, B)) {
        self.first[i as usize] = value.0;
        self.second[i as usize] = value.1;
    }
    pub fn fill(&mut self, value: (A, B), size: i64) {
        self.first[..size as usize].fill(value.0);
        self.second[..size as usize].fill(value.1);
    }
    pub fn as_const(&self) -> SoaPtr2<'_, A, B> {
        SoaPtr2 { first: self.first, second: self.second }
    }
}

/// Heterogeneous 3-component SoA pointer.
#[derive(Clone, Copy, Debug)]
pub struct SoaPtr3<'a, A, B, C> {
    pub first: &'a [A],
    pub second: &'a [B],
    pub third: &'a [C],
}
impl<A: Copy, B: Copy, C: Copy> SoaPtr3<'_, A, B, C> {
    pub fn get(&self, i: i64) -> (A, B, C) {
        (self.first[i as usize], self.second[i as usize], self.third[i as usize])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn soa_read_write() {
        let mut xs = [0f32; 3];
        let mut ys = [0f32; 3];
        let mut zs = [0f32; 3];
        {
            let mut ptr = MutableSoaPtr::<[f32; 3], 3>::new([&mut xs, &mut ys, &mut zs]);
            ptr.set(1, &[1.0, 2.0, 3.0]);
            ptr.fill(&[9.0, 9.0, 9.0], 1);
            assert_eq!(ptr.get(1), [1.0, 2.0, 3.0]);
            let mut out = [[0f32; 3]; 2];
            ptr.get_multiple(&mut out);
            assert_eq!(out, [[9.0, 9.0, 9.0], [1.0, 2.0, 3.0]]);
        }
        assert_eq!(xs, [9.0, 1.0, 0.0]);
        let ptr = SoaPtr::<[f32; 3], 3>::new([&xs, &ys, &zs]);
        assert_eq!(ptr.data_at(2), &zs);
    }
}

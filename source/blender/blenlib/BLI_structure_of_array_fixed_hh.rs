//! Rust port of upstream Blender file `source/blender/blenlib/BLI_structure_of_array_fixed.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_structure_of_array_fixed.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 114;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

//! `FixedSoaArray`: the SoA counterpart of a fixed-size array. E.g.
//! `FixedSoaArray<[f32;3], 4>` stores XXXXYYYYZZZZ while still allowing
//! access as `[f32; 3]` values.
//!
//! Partial: homogeneous components plus a 2-component heterogeneous
//! variant; arbitrary struct component sequences are not covered.

/// A value split into `N` homogeneous components (see
/// `BLI_structure_of_array_pointer.hh`).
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

pub struct FixedSoaArray<T, const N: usize, const CAPACITY: usize>
where T: SoaValue<N> {
    arrays: [[T::Component; CAPACITY]; N],
}
impl<T, const N: usize, const CAPACITY: usize> FixedSoaArray<T, N, CAPACITY>
where T: SoaValue<N>, T::Component: Default {
    pub fn new() -> Self {
        Self { arrays: [[T::Component::default(); CAPACITY]; N] }
    }
    /// Initialize the first `size` elements from component slices.
    pub fn from_components(values: [&[T::Component]; N], size: i64) -> Self {
        let mut array = Self::new();
        array.set_multiple_components(values, size);
        array
    }
    pub fn data<const I: usize>(&self) -> &[T::Component; CAPACITY] { &self.arrays[I] }
    pub fn data_mut<const I: usize>(&mut self) -> &mut [T::Component; CAPACITY] {
        &mut self.arrays[I]
    }
    pub fn data_at(&self, i: i64) -> &[T::Component; CAPACITY] {
        assert!(i >= 0 && (i as usize) < N);
        &self.arrays[i as usize]
    }
    pub fn data_at_mut(&mut self, i: i64) -> &mut [T::Component; CAPACITY] {
        assert!(i >= 0 && (i as usize) < N);
        &mut self.arrays[i as usize]
    }
    pub fn assert_valid_index(&self, i: i64) {
        assert!(i >= 0 && (i as usize) < CAPACITY);
    }
    pub fn assert_valid_range(&self, size: i64) {
        assert!(size >= 0 && (size as usize) <= CAPACITY);
    }
    pub fn get(&self, i: i64) -> T {
        self.assert_valid_index(i);
        let mut components = [self.arrays[0][i as usize]; N];
        for (c, slot) in components.iter_mut().enumerate() {
            *slot = self.arrays[c][i as usize];
        }
        T::from_components(components)
    }
    pub fn get_multiple(&self, r_values: &mut [T]) {
        self.assert_valid_range(r_values.len() as i64);
        for (i, value) in r_values.iter_mut().enumerate() {
            *value = self.get(i as i64);
        }
    }
    pub fn set(&mut self, i: i64, value: &T) {
        self.assert_valid_index(i);
        for (c, component) in value.to_components().into_iter().enumerate() {
            self.arrays[c][i as usize] = component;
        }
    }
    pub fn set_multiple(&mut self, values: &[T]) {
        self.assert_valid_range(values.len() as i64);
        for (i, value) in values.iter().enumerate() {
            self.set(i as i64, value);
        }
    }
    pub fn set_multiple_components(&mut self, values: [&[T::Component]; N], size: i64) {
        self.assert_valid_range(size);
        for c in 0..N {
            self.arrays[c][..size as usize].copy_from_slice(&values[c][..size as usize]);
        }
    }
    pub fn fill(&mut self, value: &T, size: i64) {
        self.assert_valid_range(size);
        for (c, component) in value.to_components().into_iter().enumerate() {
            self.arrays[c][..size as usize].fill(component);
        }
    }
}
impl<T, const N: usize, const CAPACITY: usize> Default for FixedSoaArray<T, N, CAPACITY>
where T: SoaValue<N>, T::Component: Default {
    fn default() -> Self { Self::new() }
}

/// Heterogeneous 2-component fixed SoA array.
pub struct FixedSoaArray2<A, B, const CAPACITY: usize> {
    pub first: [A; CAPACITY],
    pub second: [B; CAPACITY],
}
impl<A: Copy + Default, B: Copy + Default, const CAPACITY: usize>
    FixedSoaArray2<A, B, CAPACITY> {
    pub fn new() -> Self {
        Self { first: [A::default(); CAPACITY], second: [B::default(); CAPACITY] }
    }
    pub fn get(&self, i: i64) -> (A, B) {
        assert!(i >= 0 && (i as usize) < CAPACITY);
        (self.first[i as usize], self.second[i as usize])
    }
    pub fn set(&mut self, i: i64, value: (A, B)) {
        assert!(i >= 0 && (i as usize) < CAPACITY);
        self.first[i as usize] = value.0;
        self.second[i as usize] = value.1;
    }
    pub fn fill(&mut self, value: (A, B), size: i64) {
        assert!(size >= 0 && (size as usize) <= CAPACITY);
        self.first[..size as usize].fill(value.0);
        self.second[..size as usize].fill(value.1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fixed_soa_layout() {
        let mut array = FixedSoaArray::<[f32; 3], 3, 4>::new();
        array.set_multiple(&[[1.0, 2.0, 3.0], [4.0, 5.0, 6.0]]);
        // Stored as XXXX YYYY ZZZZ.
        assert_eq!(array.data::<0>(), &[1.0, 4.0, 0.0, 0.0]);
        assert_eq!(array.data::<1>(), &[2.0, 5.0, 0.0, 0.0]);
        assert_eq!(array.get(1), [4.0, 5.0, 6.0]);
        array.fill(&[7.0, 8.0, 9.0], 2);
        assert_eq!(array.get(0), [7.0, 8.0, 9.0]);
    }
}

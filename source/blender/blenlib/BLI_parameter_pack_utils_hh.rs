//! Rust port of upstream Blender file `source/blender/blenlib/BLI_parameter_pack_utils.hh` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_parameter_pack_utils.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 130;
/// Conversion status of this file.
pub const STATUS: &str = "written";


//! Compile-time value/type sequences (upstream parameter-pack utilities),
//! expressed with const generics and fixed-size arrays.

use std::marker::PhantomData;

/// A type that encodes a specific value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TypeForValue<T, const ELEMENT: usize>(PhantomData<T>);
impl<T, const ELEMENT: usize> TypeForValue<T, ELEMENT> {
    pub const VALUE: usize = ELEMENT;
}

/// Pass a type as a value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TypeTag<T>(PhantomData<T>);
impl<T> TypeTag<T> {
    pub const fn new() -> Self { Self(PhantomData) }
}

/// A list of values of the same type, known at compile time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ValueSequence<T, const N: usize> {
    pub values: [T; N],
}
impl<T: Copy + PartialEq, const N: usize> ValueSequence<T, N> {
    pub const fn size(&self) -> usize { N }
    pub const fn at_index(&self, index: usize) -> T { self.values[index] }
    pub fn contains(&self, element: T) -> bool { self.values.contains(&element) }
}

/// `N` copies of `value` (upstream `make_value_sequence`).
pub const fn make_value_sequence<T: Copy, const N: usize>(value: T) -> ValueSequence<T, N> {
    ValueSequence { values: [value; N] }
}

/// Sequence of `value1` at `value1_indices`, `value2` elsewhere
/// (upstream `make_two_value_sequence`).
pub fn make_two_value_sequence<T: Copy, const N: usize>(
    value1: T,
    value2: T,
    value1_indices: &[usize],
) -> ValueSequence<T, N> {
    let mut values = [value2; N];
    for &i in value1_indices {
        if i < N { values[i] = value1; }
    }
    ValueSequence { values }
}

/// Count of types in a list (upstream `TypeSequence::size`).
#[macro_export]
macro_rules! type_sequence_size {
    ($($t:ty),* $(,)?) => { <[()]>::len(&[$( { let _ = core::marker::PhantomData::<$t>; () } ),*]) };
}

#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum MyEnum { A, B }
    #[test]
    fn sequences() {
        assert_eq!(make_value_sequence::<MyEnum, 3>(MyEnum::A).values,
                   [MyEnum::A, MyEnum::A, MyEnum::A]);
        let two = make_two_value_sequence::<MyEnum, 5>(MyEnum::A, MyEnum::B, &[1, 2]);
        assert_eq!(two.values, [MyEnum::B, MyEnum::A, MyEnum::A, MyEnum::B, MyEnum::B]);
        assert!(two.contains(MyEnum::A));
        assert_eq!(two.size(), 5);
        assert_eq!(crate::type_sequence_size!(i32, f32, bool), 3);
    }
}

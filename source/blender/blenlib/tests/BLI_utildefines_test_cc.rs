//! Rust port of upstream Blender file `source/blender/blenlib/tests/BLI_utildefines_test.cc` (commit 7d892b4e).
//! Write-only conversion: tests are written but not run in this wave.
//! Self-contained minimal local subject (ARRAY_SIZE / BOUNDED_ARRAY_TYPE_SIZE
//! as const generics) below the header consts. Upstream `static_assert`s
//! become const assertions.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/tests/BLI_utildefines_test.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 45;
/// Conversion status of this file.
pub const STATUS: &str = "written";

// ---- Minimal local subject ----

/// Upstream `ARRAY_SIZE(array)`.
pub const fn array_size<T, const N: usize>(_array: &[T; N]) -> usize {
    N
}

/// Upstream `BOUNDED_ARRAY_TYPE_SIZE<decltype(array)>()`.
pub const fn bounded_array_type_size<T, const N: usize>() -> usize {
    let _ = std::marker::PhantomData::<T>;
    N
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn array_size_test() {
        {
            let bounded_char = [0i32; 5];
            const _: () = assert!(array_size(&[0i32; 5]) == 5);
            assert_eq!(array_size(&bounded_char), 5);
        }
        {
            let bounded_char: [*const i32; 5] = [std::ptr::null(); 5];
            const _: () = assert!(array_size(&[std::ptr::null::<i32>(); 5]) == 5);
            assert_eq!(array_size(&bounded_char), 5);
        }
    }

    #[test]
    fn bounded_array_type_size_test() {
        {
            let _bounded_char = [0i32; 5];
            const _: () = assert!(bounded_array_type_size::<i32, 5>() == 5);
        }
        {
            let _bounded_char: [*const i32; 5] = [std::ptr::null(); 5];
            const _: () = assert!(bounded_array_type_size::<*const i32, 5>() == 5);
        }
        {
            struct MyType {
                array: [i32; 12],
            }
            let _my_type = MyType { array: [0; 12] };
            const _: () = assert!(bounded_array_type_size::<i32, 12>() == 12);
        }
    }
}

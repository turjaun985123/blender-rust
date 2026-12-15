//! Rust port of upstream Blender file `intern/cycles/test/util_types_base_test.cpp` (Cycles test).
//! Self-contained: the code under test is a local stand-in, cases mirror upstream.
pub const ORIGINAL_PATH: &str = "intern/cycles/test/util_types_base_test.cpp";
pub const ORIGINAL_LINES: u32 = 132;
pub const STATUS: &str = "written";

//! Integer rounding helpers (util/types_base.h).
pub fn divide_up(x: i64, y: i64) -> i64 { (x + y - 1) / y }
pub fn divide_up_by_shift(x: i64, shift: u32) -> i64 { (x + (1i64 << shift) - 1) >> shift }
pub fn align_up(x: i64, align: i64) -> i64 { divide_up(x, align) * align }
pub fn round_up(x: i64, multiple: i64) -> i64 { divide_up(x, multiple) * multiple }
pub fn round_down(x: i64, multiple: i64) -> i64 { (x / multiple) * multiple }
/// Note upstream: 0 counts as a power of two here.
pub fn is_power_of_two(x: u64) -> bool { x & x.wrapping_sub(1) == 0 }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn divide_up_cases() {
        for (x, y, want) in [(0,1,0),(1,1,1),(2,1,2),(0,2,0),(1,2,1),(2,2,1),(3,2,2),
                             (4,2,2),(10,3,4),(11,3,4),(12,3,4),(1234567,100,12346)] {
            assert_eq!(divide_up(x, y), want);
        }
    }
    #[test] fn divide_up_by_shift_cases() {
        for (x, s, want) in [(0,0,0),(1,0,1),(0,1,0),(1,1,1),(2,1,1),(3,1,2),
                             (0,2,0),(1,2,1),(4,2,1),(5,2,2),(8,2,2),
                             (10240,10,10),(10241,10,11)] {
            assert_eq!(divide_up_by_shift(x, s), want);
        }
    }
    #[test] fn align_up_cases() {
        for (x, a, want) in [(0,1,0),(1,1,1),(2,1,2),(0,4,0),(1,4,4),(2,4,4),(3,4,4),
                             (4,4,4),(5,4,8),(0,16,0),(1,16,16),(15,16,16),(16,16,16),
                             (17,16,32),(123456,1024,123904)] {
            assert_eq!(align_up(x, a), want);
        }
    }
    #[test] fn round_up_down_cases() {
        for (x, m, want) in [(0,1,0),(1,1,1),(2,1,2),(0,5,0),(1,5,5),(4,5,5),(5,5,5),
                             (6,5,10),(10,3,12),(11,3,12),(12,3,12),(1000000,7,1000006)] {
            assert_eq!(round_up(x, m), want);
        }
        for (x, m, want) in [(0,1,0),(1,1,1),(2,1,2),(0,5,0),(1,5,0),(4,5,0),(5,5,5),
                             (6,5,5),(10,3,9),(11,3,9),(12,3,12),(1000000,7,999999)] {
            assert_eq!(round_down(x, m), want);
        }
    }
    #[test] fn is_power_of_two_cases() {
        for (x, want) in [(0u64,true),(1,true),(2,true),(3,false),(4,true),(5,false),
                          (6,false),(7,false),(8,true),(1024,true),(1023,false),
                          (1025,false),(1<<60,true),((1<<60)+1,false)] {
            assert_eq!(is_power_of_two(x), want, "{x}");
        }
    }
}

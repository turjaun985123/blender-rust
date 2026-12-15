//! Rust port of upstream Blender file `intern/cycles/test/util_math_test.cpp` (Cycles test).
//! Self-contained: the code under test is a local stand-in, cases mirror upstream.
pub const ORIGINAL_PATH: &str = "intern/cycles/test/util_math_test.cpp";
pub const ORIGINAL_LINES: u32 = 49;
pub const STATUS: &str = "written";

//! Power-of-two and bit-reversal helpers (util/math.h).
pub fn next_power_of_two(x: u32) -> u32 {
    // Strictly greater power of two; 0 -> 1, 1 -> 2, 4 -> 8.
    if x == 0 { return 1; }
    1u32 << (32 - x.leading_zeros())
}
pub fn prev_power_of_two(x: u32) -> u32 {
    // Strictly smaller power of two; 0 -> 0, 1 -> 1, 8 -> 4.
    if x <= 1 { return x; }
    1u32 << (31 - (x - 1).leading_zeros())
}
pub fn reverse_integer_bits(x: u32) -> u32 { x.reverse_bits() }
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn next_power_of_two_cases() {
        assert_eq!(next_power_of_two(0), 1);
        assert_eq!(next_power_of_two(1), 2);
        assert_eq!(next_power_of_two(2), 4);
        assert_eq!(next_power_of_two(3), 4);
        assert_eq!(next_power_of_two(4), 8);
    }
    #[test] fn prev_power_of_two_cases() {
        for (x, want) in [(0,0),(1,1),(2,1),(3,2),(4,2),(5,4),(6,4),(7,4),(8,4)] {
            assert_eq!(prev_power_of_two(x), want, "{x}");
        }
    }
    #[test] fn reverse_integer_bits_cases() {
        for (x, want) in [(0xFFFFFFFFu32,0xFFFFFFFF),(0,0),(1,0x80000000),
                          (0x80000000,1),(0xFFFF0000,0x0000FFFF),(0x0000FFFF,0xFFFF0000),
                          (0x00FF0000,0x0000FF00),(0x0000FF00,0x00FF0000),
                          (0xAAAAAAAA,0x55555555)] {
            assert_eq!(reverse_integer_bits(x), want);
        }
    }
}

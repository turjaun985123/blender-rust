// Rust port of upstream Blender file `source/blender/blenlib/intern/fftw.cc` (commit 7d892b4e).
// Write-only conversion: tests are written but not run in this wave.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/intern/fftw.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 98;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

// FFTW helpers: choosing transform sizes FFTW handles well, and
// initializing FFTW's threading.
//
// Omission: without the FFTW library/crate, `initialize_float` is a
// no-op (as it is upstream in non-FFTW builds) and the TBB parallel
// loop callback for FFTW is not registered. The size computation is
// complete.

/// Whether FFTW support is compiled in (never, in this port).
pub const WITH_FFTW3: bool = false;

/// 7-smooth ("humble") number check: only prime factors 2, 3, 5, 7.
fn is_humble_number(mut n: i32) -> bool {
    if n <= 1 {
        return true;
    }
    for p in [2, 3, 5, 7] {
        while n % p == 0 {
            n /= p;
        }
    }
    n == 1
}

/// Smallest even humble number >= `n`.
fn find_next_even_humble_number(mut n: i32) -> i32 {
    if n % 2 == 1 {
        n += 1;
    }
    loop {
        if is_humble_number(n) {
            return n;
        }
        n += 2;
    }
}

/// Optimal size for a real transform: FFTW prefers
/// 2^a * 3^b * 5^c * 7^d (ignoring the 11/13 factors) and even sizes;
/// this returns the next even humble number >= `size`.
pub fn optimal_size_for_real_transform(size: i32) -> i32 {
    find_next_even_humble_number(size)
}

/// 2D form (`int2` overload).
pub fn optimal_size_for_real_transform_2d(size: [i32; 2]) -> [i32; 2] {
    [
        optimal_size_for_real_transform(size[0]),
        optimal_size_for_real_transform(size[1]),
    ]
}

/// Initialize FFTW float threading. No-op without FFTW (see module note);
/// upstream calls `fftwf_init_threads`, makes the planner thread-safe,
/// sets the thread count, and registers a parallel-loop callback.
pub fn initialize_float() {}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn optimal_sizes() {
        assert_eq!(optimal_size_for_real_transform(1), 2);
        assert_eq!(optimal_size_for_real_transform(2), 2);
        assert_eq!(optimal_size_for_real_transform(3), 4);
        assert_eq!(optimal_size_for_real_transform(11), 12);
        assert_eq!(optimal_size_for_real_transform(13), 14);
        assert_eq!(optimal_size_for_real_transform(17), 18);
        assert_eq!(optimal_size_for_real_transform(100), 100);
        // 102 = 2*3*17 and 104 = 8*13 are not 7-smooth (upstream
        // ignores the 11/13 factors), so the next even humble is 108.
        assert_eq!(optimal_size_for_real_transform(101), 108);
        assert_eq!(optimal_size_for_real_transform_2d([17, 19]), [18, 20]);
        initialize_float();
    }
}

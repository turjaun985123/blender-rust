//! Rust port of upstream Blender file `source/blender/blenlib/BLI_fftw.hh`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! FFTW helpers (`blender::fftw`): optimal padded sizes for real-to-complex
//! transforms, and float-FFTW initialisation.
//! Omission: `initialize_float` does not call into FFTW/TBB (no FFI wired);
//! upstream it is also a no-op when built without FFTW3, which is the
//! behaviour preserved here. The size computation is complete (upstream
//! defines it in `intern/fftw.cc`).
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenlib/BLI_fftw.hh";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 30;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

/// 2-component integer vector (upstream `int2`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Int2 {
    pub x: i32,
    pub y: i32,
}

/// Whether `n` is 7-smooth ("humble"): of the form 2^a*3^b*5^c*7^d.
/// Values <= 1 count as humble, as upstream.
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
    if n % 2 != 0 {
        n += 1;
    }
    while !is_humble_number(n) {
        n += 2;
    }
    n
}

/// Optimal FFTW size >= `size` for a real transform
/// (`optimal_size_for_real_transform`): FFTW favours 2^a*3^b*5^c*7^d
/// (ignoring its limited 11/13 factors) and even sizes for real data,
/// so input can be zero-padded to this size for speed.
pub fn optimal_size_for_real_transform(size: i32) -> i32 {
    find_next_even_humble_number(size)
}

/// Per-component optimal size for a 2D real transform.
pub fn optimal_size_for_real_transform_2d(size: Int2) -> Int2 {
    Int2 {
        x: optimal_size_for_real_transform(size.x),
        y: optimal_size_for_real_transform(size.y),
    }
}

/// Whether float FFTW threading was initialised by [`initialize_float`].
/// Always `false` here: see the omission note at the top of this file.
pub const FFTW_FLOAT_INITIALIZED: bool = false;

/// Initialise float FFTW threading/planner thread-safety
/// (`initialize_float`). No-op without FFTW3, as upstream; the FFTW/TBB
/// hookup itself is the documented omission.
pub fn initialize_float() {}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn optimal_sizes() {
        assert_eq!(optimal_size_for_real_transform(1), 2);
        assert_eq!(optimal_size_for_real_transform(2), 2);
        assert_eq!(optimal_size_for_real_transform(3), 4); // even, humble
        assert_eq!(optimal_size_for_real_transform(7), 8);
        assert_eq!(optimal_size_for_real_transform(11), 12);
        assert_eq!(optimal_size_for_real_transform(13), 14);
        assert_eq!(optimal_size_for_real_transform(100), 100); // 2^2*5^2
        assert_eq!(optimal_size_for_real_transform(101), 108); // 2^2*3^3
        assert_eq!(
            optimal_size_for_real_transform_2d(Int2 { x: 11, y: 13 }),
            Int2 { x: 12, y: 14 }
        );
        initialize_float(); // must not panic
        assert!(!FFTW_FLOAT_INITIALIZED);
    }
}

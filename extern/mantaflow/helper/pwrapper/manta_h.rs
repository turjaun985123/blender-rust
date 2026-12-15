//! Umbrella header for the Mantaflow Python wrapper (`pwrapper`).
//! Third-party: Mantaflow (Tobias Pfaff, Nils Thuerey), Apache License 2.0.
//! Reimplemented in Rust; no verbatim C++.
//!
//! The original does two things: it neutralises the preprocessor keywords
//! the solver sources are annotated with (`KERNEL`, `PYTHON`, `returns`,
//! `alias`) so plain C++ tooling/autocompletion can read them, and it pulls
//! in the wrapper headers in a fixed order. Both are modelled here: the
//! keywords as Rust macros with the same "expand to declarations / nothing"
//! behaviour, and the include list as data. The `KERNEL` expansion declares
//! the loop indices every kernel body may use; that is `KernelIndices`.
pub const ORIGINAL_PATH: &str = "extern/mantaflow/helper/pwrapper/manta.h";
pub const ORIGINAL_LINES: u32 = 31;
pub const STATUS: &str = "written";

/// Headers included by the umbrella, in order. `general.h` and
/// `fluidsolver.h` live in `preprocessed/`, the vector headers in
/// `helper/util/`, the rest beside this file in `helper/pwrapper/`.
pub const INCLUDES: &[&str] = &[
    "general.h",
    "vectorbase.h",
    "vector4d.h",
    "registry.h",
    "pclass.h",
    "pconvert.h",
    "fluidsolver.h",
];

/// The variables `KERNEL(...)` declares in the original: the current cell
/// coordinates `i, j, k`, its flat `idx`, and the grid extents `X, Y, Z`.
/// Kernel bodies read these as if they were locals supplied by the loop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KernelIndices {
    pub i: i32,
    pub j: i32,
    pub k: i32,
    pub idx: i32,
    pub x: i32,
    pub y: i32,
    pub z: i32,
}

impl KernelIndices {
    /// Flat index of `(i, j, k)` in a grid of extents `(x, y, z)`, using
    /// Mantaflow's x-fastest layout: `i + x * (j + y * k)`.
    pub fn flat_index(i: i32, j: i32, k: i32, x: i32, y: i32) -> i32 {
        i + x * (j + y * k)
    }

    pub fn new(i: i32, j: i32, k: i32, x: i32, y: i32, z: i32) -> Self {
        Self { i, j, k, idx: Self::flat_index(i, j, k, x, y), x, y, z }
    }

    pub fn in_bounds(&self) -> bool {
        self.i >= 0 && self.i < self.x && self.j >= 0 && self.j < self.y && self.k >= 0
            && self.k < self.z
    }

    /// Every index tuple of an `x * y * z` grid in kernel-loop order
    /// (k outermost, i innermost), as the preprocessed loop nest visits them.
    pub fn iter_grid(x: i32, y: i32, z: i32) -> impl Iterator<Item = Self> {
        (0..z).flat_map(move |k| {
            (0..y).flat_map(move |j| (0..x).map(move |i| Self::new(i, j, k, x, y, z)))
        })
    }
}

/// `KERNEL(...)`: in solver sources this annotates a kernel function; here
/// it expands to the index declarations a kernel body expects, bound from a
/// `KernelIndices` value. Usage: `manta_kernel!(ctx);` then read `i`, `idx`.
#[macro_export]
macro_rules! manta_kernel {
    ($ctx:expr) => {
        let __manta_ctx = $ctx;
        #[allow(non_snake_case, unused_variables)]
        let (i, j, k, idx, X, Y, Z) = (
            __manta_ctx.i, __manta_ctx.j, __manta_ctx.k, __manta_ctx.idx,
            __manta_ctx.x, __manta_ctx.y, __manta_ctx.z,
        );
    };
}

/// `PYTHON(...)`: marks a declaration for the Python binding generator;
/// expands to nothing for the compiler, exactly as in the original.
#[macro_export]
macro_rules! manta_python {
    ($($t:tt)*) => {};
}

/// `returns(X)`: declares the kernel's return type for the preprocessor;
/// the original expands to `extern X;`, a declaration with no effect on the
/// surrounding code. Modelled as a type-level marker.
#[derive(Clone, Copy, Debug, Default)]
pub struct Returns<T>(pub std::marker::PhantomData<T>);

/// `alias` is `typedef` in the original; the Rust equivalent is a type
/// alias, so no macro is needed. This table records the keyword mapping
/// alongside the other three for tools that scan solver sources.
pub const KEYWORD_MAP: &[(&str, &str)] = &[
    ("KERNEL(...)", "declare i, j, k, idx, X, Y, Z"),
    ("PYTHON(...)", "expands to nothing"),
    ("returns(X)", "extern X; (declaration only)"),
    ("alias", "typedef"),
];

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn grid_iteration() {
        let cells: Vec<_> = KernelIndices::iter_grid(2, 2, 2).collect();
        assert_eq!(cells.len(), 8);
        assert_eq!(cells[0], KernelIndices::new(0, 0, 0, 2, 2, 2));
        assert_eq!(cells[7].idx, 7);
        assert!(cells.iter().all(|c| c.in_bounds()));
        assert_eq!(KernelIndices::flat_index(1, 1, 1, 4, 3), 1 + 4 * (1 + 3));
    }
    #[test]
    fn includes_order() {
        assert_eq!(INCLUDES.first(), Some(&"general.h"));
        assert_eq!(INCLUDES.last(), Some(&"fluidsolver.h"));
        assert_eq!(KEYWORD_MAP.len(), 4);
    }
}

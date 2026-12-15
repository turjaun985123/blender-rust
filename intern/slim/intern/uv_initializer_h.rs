//! Declarations for fixed-convex-border UV initialization (Tutte /
//! harmonic / mean-value coordinates), mapping boundary vertices to
//! a circle, and counting flipped triangles. Definitions in
//! `uv_initializer.cpp`. Note: the second `harmonic` overload
//! (power-of-harmonic-operator form) is declared upstream but has no
//! definition in the module; it is declared here the same way.

pub const ORIGINAL_PATH: &str = "intern/slim/intern/uv_initializer.h";
pub const ORIGINAL_LINES: u32 = 62;
pub const STATUS: &str = "written";

/// Fixed-border parameterization method (upstream global `enum
/// Method`, outside the `slim` namespace).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Method {
    Tutte,
    Harmonic,
    Mvc,
}

/// Shared inputs of the border parameterizations: `f` #F×3 faces,
/// `v` #V×3 positions, `e` directed edges (each undirected edge twice,
/// boundary edges once — boundary vertices are the first `bnd.len()`
/// vertices), `el` edge lengths, `bnd` boundary vertex indices,
/// `bnd_uv` their fixed UVs; `uv` #V×2 is filled in place.
pub trait UvInitializer {
    fn convex_border_parameterization(
        f: &[[usize; 3]],
        v: &[[f64; 3]],
        e: &[[usize; 2]],
        el: &[f64],
        bnd: &[usize],
        bnd_uv: &[[f64; 2]],
        uv: &mut [[f64; 2]],
        method: Method,
    );
    fn mvc(
        f: &[[usize; 3]],
        v: &[[f64; 3]],
        e: &[[usize; 2]],
        el: &[f64],
        bnd: &[usize],
        bnd_uv: &[[f64; 2]],
        uv: &mut [[f64; 2]],
    );
    fn harmonic(
        f: &[[usize; 3]],
        v: &[[f64; 3]],
        e: &[[usize; 2]],
        el: &[f64],
        bnd: &[usize],
        bnd_uv: &[[f64; 2]],
        uv: &mut [[f64; 2]],
    );
    fn tutte(
        f: &[[usize; 3]],
        v: &[[f64; 3]],
        e: &[[usize; 2]],
        el: &[f64],
        bnd: &[usize],
        bnd_uv: &[[f64; 2]],
        uv: &mut [[f64; 2]],
    );
    /// Declared upstream, never defined: harmonic parameterization
    /// from a boundary matrix `b` and a power of the operator.
    fn harmonic_power(
        v: &[[f64; 3]],
        f: &[[usize; 3]],
        b: &[[usize; 3]],
        bnd_uv: &[[f64; 2]],
        power_of_harmonic_operation: i32,
        uv: &mut [[f64; 2]],
    );
    /// Places rows evenly on the circle of radius 0.5 around (0.5, 0.5).
    fn map_vertices_to_convex_border(vertex_positions: &mut [[f64; 2]]);
    /// Number of triangles with negative signed area in `uv`.
    fn count_flips(f: &[[usize; 3]], uv: &[[f64; 2]]) -> usize;
}

//! Declaration of the least-squares relocation of an initialized UV
//! map onto the pinned-vertex positions (translation / rotation /
//! uniform scale). Definition in `least_squares_relocator.cpp`.

pub const ORIGINAL_PATH: &str = "intern/slim/intern/least_squares_relocator.h";
pub const ORIGINAL_LINES: u32 = 17;
pub const STATUS: &str = "written";

/// Stand-in for `slim::SLIMData` with the fields the relocator uses:
/// `v_o` #V×2 UV positions, `f` #F×3 triangles (winding may be
/// flipped when reflection is allowed), `b` pinned indices, `bc`
/// #b×2 pinned positions.
#[derive(Clone, Debug, Default)]
pub struct SlimData {
    pub valid: bool,
    pub v_o: Vec<[f64; 2]>,
    pub f: Vec<[usize; 3]>,
    pub b: Vec<usize>,
    pub bc: Vec<[f64; 2]>,
    pub reflection_mode: i32,
    pub skip_initialization: bool,
}

/// If the map was just initialized (not skipped) and pins exist,
/// transform `v_o` to best match the pin positions; otherwise no-op.
pub trait LeastSquaresRelocator {
    fn transform_initialization_if_necessary(&mut self);
}

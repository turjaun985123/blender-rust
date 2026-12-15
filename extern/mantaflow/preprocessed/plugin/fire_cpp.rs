//! Rust port of Mantaflow `plugin/fire.cpp` (preprocessed/generated upstream).
//!
//! Third-party code: Mantaflow fluid solver framework, Apache License 2.0
//! (see `extern/mantaflow/README.blender`). This is an independent Rust
//! reimplementation of the public behaviour, not a verbatim translation.
//! The generated Python registration (`_W_*`/`PbRegister_*`), the TBB
//! kernel scaffolding (`KernelBase`, `run`/`operator()`) and the solver
//! parent/`getDt()` plumbing are not ported; `dt` is an explicit argument.
//! Interior cells only are visited, matching the generated kernel range
//! (boundary layer excluded in x/y, and in z for 3-D grids).

pub const ORIGINAL_PATH: &str = "extern/mantaflow/preprocessed/plugin/fire.cpp";
pub const ORIGINAL_LINES: u32 = 435;
pub const STATUS: &str =
    "written-partial: PbRegister/Python wrappers, TBB KernelBase scaffolding, FluidSolver parent dt lookup unported; colour channels all-or-none instead of independently optional";

/// Mantaflow `Real`.
pub type Real = f32;
/// `VECTOR_EPSILON` threshold used by the kernels.
pub const VECTOR_EPSILON: Real = 1e-6;

/// Minimal dense grid standing in for `Grid<Real>` (x fastest).
#[derive(Clone, Debug, PartialEq)]
pub struct Grid {
    pub size: [usize; 3],
    pub data: Vec<Real>,
}

impl Grid {
    pub fn new(size: [usize; 3], fill: Real) -> Self {
        Self { size, data: vec![fill; size[0] * size[1] * size[2]] }
    }
    pub fn is_3d(&self) -> bool {
        self.size[2] > 1
    }
    pub fn index(&self, i: usize, j: usize, k: usize) -> usize {
        (k * self.size[1] + j) * self.size[0] + i
    }
    pub fn get(&self, i: usize, j: usize, k: usize) -> Real {
        self.data[self.index(i, j, k)]
    }
    pub fn set(&mut self, i: usize, j: usize, k: usize, v: Real) {
        let idx = self.index(i, j, k);
        self.data[idx] = v;
    }
    fn same_shape(&self, other: &Grid) -> bool {
        self.size == other.size
    }
}

/// Parameters of `processBurn`, with the upstream defaults.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BurnParams {
    pub burning_rate: Real,
    pub flame_smoke: Real,
    pub ignition_temp: Real,
    pub max_temp: Real,
    pub flame_smoke_color: [Real; 3],
}

impl Default for BurnParams {
    fn default() -> Self {
        Self {
            burning_rate: 0.75,
            flame_smoke: 1.0,
            ignition_temp: 1.25,
            max_temp: 1.75,
            flame_smoke_color: [0.7, 0.7, 0.7],
        }
    }
}

/// Optional grids touched by burning: smoke colour channels and heat.
/// Each, when present, must match the fuel grid shape to be updated.
#[derive(Default)]
pub struct BurnAux<'a> {
    pub red: Option<&'a mut Grid>,
    pub green: Option<&'a mut Grid>,
    pub blue: Option<&'a mut Grid>,
    pub heat: Option<&'a mut Grid>,
}

/// One cell of `KnProcessBurn::op`. Returns nothing; mutates in place.
/// Split out so the arithmetic can be unit-tested without a full grid.
#[allow(clippy::too_many_arguments)]
pub fn process_burn_cell(
    fuel: &mut Real,
    density: &mut Real,
    react: &mut Real,
    color: Option<&mut [Real; 3]>,
    heat: Option<&mut Real>,
    params: &BurnParams,
    dt: Real,
) {
    let orig_fuel = *fuel;
    let orig_smoke = *density;
    *fuel = (*fuel - params.burning_rate * dt).max(0.0);
    let flame = if orig_fuel > VECTOR_EPSILON {
        *react *= *fuel / orig_fuel;
        react.powf(0.5)
    } else {
        *react = 0.0;
        0.0
    };
    // Partially-burned fuel emits proportionally more smoke.
    let mut smoke_emit = if orig_fuel < 1.0 { (1.0 - orig_fuel) * 0.5 } else { 0.0 };
    smoke_emit = (smoke_emit + 0.5) * (orig_fuel - *fuel) * 0.1 * params.flame_smoke;
    *density = (*density + smoke_emit).clamp(0.0, 1.0);
    if let Some(heat) = heat {
        if flame != 0.0 {
            *heat = (1.0 - flame) * params.ignition_temp + flame * params.max_temp;
        }
    }
    if smoke_emit > VECTOR_EPSILON {
        if let Some(color) = color {
            let smoke_factor = *density / (orig_smoke + smoke_emit);
            for c in 0..3 {
                color[c] = (color[c] + params.flame_smoke_color[c] * smoke_emit) * smoke_factor;
            }
        }
    }
}

/// `processBurn`: consume fuel, scale the reaction field, emit smoke,
/// and optionally write heat and tint the smoke colour.
pub fn process_burn(
    fuel: &mut Grid,
    density: &mut Grid,
    react: &mut Grid,
    aux: BurnAux<'_>,
    params: &BurnParams,
    dt: Real,
) {
    assert!(fuel.same_shape(density) && fuel.same_shape(react), "grid shape mismatch");
    let BurnAux { mut red, mut green, mut blue, mut heat } = aux;
    let [nx, ny, nz] = fuel.size;
    let (k_lo, k_hi) = if fuel.is_3d() { (1, nz - 1) } else { (0, 1) };
    for k in k_lo..k_hi {
        for j in 1..ny.saturating_sub(1) {
            for i in 1..nx.saturating_sub(1) {
                let idx = fuel.index(i, j, k);
                // Gather optional channel values, run the cell, write back.
                let mut color = match (&red, &green, &blue) {
                    (Some(r), Some(g), Some(b)) => Some([r.data[idx], g.data[idx], b.data[idx]]),
                    _ => None,
                };
                let mut heat_val = heat.as_ref().map(|h| h.data[idx]);
                process_burn_cell(
                    &mut fuel.data[idx],
                    &mut density.data[idx],
                    &mut react.data[idx],
                    color.as_mut(),
                    heat_val.as_mut(),
                    params,
                    dt,
                );
                if let (Some(c), Some(r), Some(g), Some(b)) =
                    (color, red.as_deref_mut(), green.as_deref_mut(), blue.as_deref_mut())
                {
                    r.data[idx] = c[0];
                    g.data[idx] = c[1];
                    b.data[idx] = c[2];
                }
                if let (Some(hv), Some(h)) = (heat_val, heat.as_deref_mut()) {
                    h.data[idx] = hv;
                }
            }
        }
    }
}

/// `updateFlame` (`KnUpdateFlame`): flame = sqrt(react) where positive.
pub fn update_flame(react: &Grid, flame: &mut Grid) {
    assert!(react.same_shape(flame), "grid shape mismatch");
    let [nx, ny, nz] = react.size;
    let (k_lo, k_hi) = if react.is_3d() { (1, nz - 1) } else { (0, 1) };
    for k in k_lo..k_hi {
        for j in 1..ny.saturating_sub(1) {
            for i in 1..nx.saturating_sub(1) {
                let idx = react.index(i, j, k);
                let r = react.data[idx];
                flame.data[idx] = if r > 0.0 { r.powf(0.5) } else { 0.0 };
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn burn_consumes_fuel_and_emits_smoke() {
        let (mut fuel, mut density, mut react) = (1.0, 0.0, 1.0);
        process_burn_cell(
            &mut fuel,
            &mut density,
            &mut react,
            None,
            None,
            &BurnParams::default(),
            0.4,
        );
        assert!((fuel - 0.7).abs() < 1e-6);
        assert!((react - 0.7).abs() < 1e-6);
        // smokeEmit = 0.5 * 0.3 * 0.1 = 0.015
        assert!((density - 0.015).abs() < 1e-6);
    }

    #[test]
    fn no_fuel_clears_reaction() {
        let (mut fuel, mut density, mut react) = (0.0, 0.5, 2.0);
        process_burn_cell(
            &mut fuel,
            &mut density,
            &mut react,
            None,
            None,
            &BurnParams::default(),
            1.0,
        );
        assert_eq!(react, 0.0);
        assert_eq!(density, 0.5);
    }

    #[test]
    fn flame_is_sqrt_of_reaction_interior_only() {
        let mut react = Grid::new([3, 3, 1], 0.25);
        react.set(0, 0, 0, 4.0);
        let mut flame = Grid::new([3, 3, 1], -1.0);
        update_flame(&react, &mut flame);
        assert!((flame.get(1, 1, 0) - 0.5).abs() < 1e-6);
        assert_eq!(flame.get(0, 0, 0), -1.0); // boundary untouched
    }
}

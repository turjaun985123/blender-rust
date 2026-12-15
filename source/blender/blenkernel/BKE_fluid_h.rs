//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_fluid.h`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! Fluid simulation (Mantaflow) modifier settings: domain/flow/effector
/// types, cache configuration and field sanitization.
/// Omission: the solver itself and cache file IO.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_fluid.h";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 108;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FluidDomainType { Gas, Liquid }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FluidFlowType { Smoke, Fire, SmokeFire, Liquid, None }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FluidFlowBehavior { Inflow, Outflow, Geometry, Density }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FluidEffectorType { Collision, Guide }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FluidCacheType { Replay, Modular, Final }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FluidCacheDataFormat { Uni, OpenVdb, Raw }
pub mod fluid_border_flags {
    pub const X_NEG: i32 = 1 << 0;
    pub const X_POS: i32 = 1 << 1;
    pub const Y_NEG: i32 = 1 << 2;
    pub const Y_POS: i32 = 1 << 3;
    pub const Z_NEG: i32 = 1 << 4;
    pub const Z_POS: i32 = 1 << 5;
}

#[derive(Clone, Debug, PartialEq)]
pub struct FluidDomainSettings {
    pub domain_type: FluidDomainType,
    pub resolution_max: i32,
    pub cache_type: FluidCacheType,
    pub cache_data_format: FluidCacheDataFormat,
    pub cache_frame_start: i32,
    pub cache_frame_end: i32,
    pub cache_directory: String,
    pub border_flags: i32,
    pub time_scale: f32,
    pub gravity: [f32; 3],
    pub use_adaptive_domain: bool,
    pub use_noise: bool,
    pub use_mesh: bool,
    pub use_particles: bool,
    pub particle_radius: f32,
    pub viscosity_base: f32,
    pub viscosity_exponent: i32,
    pub surface_tension: f32,
}
impl Default for FluidDomainSettings {
    fn default() -> Self {
        Self { domain_type: FluidDomainType::Gas, resolution_max: 32,
               cache_type: FluidCacheType::Replay,
               cache_data_format: FluidCacheDataFormat::OpenVdb,
               cache_frame_start: 1, cache_frame_end: 250,
               cache_directory: String::new(), border_flags: 0,
               time_scale: 1.0, gravity: [0.0, 0.0, -9.81],
               use_adaptive_domain: false, use_noise: false,
               use_mesh: false, use_particles: false,
               particle_radius: 1.0, viscosity_base: 1.0,
               viscosity_exponent: 6, surface_tension: 0.0 }
    }
}
impl FluidDomainSettings {
    pub fn cache_startframe_set(&mut self, frame: i32) {
        self.cache_frame_start = frame.max(0);
        if self.cache_frame_end < self.cache_frame_start {
            self.cache_frame_end = self.cache_frame_start;
        }
    }
    pub fn cache_endframe_set(&mut self, frame: i32) {
        self.cache_frame_end = frame.max(self.cache_frame_start);
    }
    pub fn cachetype_mesh_set(&mut self, enabled: bool) { self.use_mesh = enabled; }
    pub fn cachetype_particle_set(&mut self, enabled: bool) {
        self.use_particles = enabled;
    }
    pub fn cachetype_noise_set(&mut self, enabled: bool) { self.use_noise = enabled; }
    pub fn domain_type_set(&mut self, domain_type: FluidDomainType) {
        self.domain_type = domain_type;
        if domain_type == FluidDomainType::Liquid {
            self.use_mesh = true;
        }
    }
    /// Clamp fields into valid ranges (`BKE_fluid_fields_sanitize`).
    pub fn fields_sanitize(&mut self) {
        self.resolution_max = self.resolution_max.clamp(4, 4096);
        self.time_scale = self.time_scale.clamp(0.0, 10.0);
        self.particle_radius = self.particle_radius.max(0.0);
        self.viscosity_base = self.viscosity_base.max(0.0);
        self.viscosity_exponent = self.viscosity_exponent.clamp(0, 10);
        self.surface_tension = self.surface_tension.max(0.0);
        if self.cache_frame_end < self.cache_frame_start {
            self.cache_frame_end = self.cache_frame_start;
        }
    }
    pub fn viscosity(&self) -> f32 {
        self.viscosity_base * 10.0f32.powi(-self.viscosity_exponent)
    }
    pub fn cache_new_name_for_current_session(&self, session: &str) -> String {
        if self.cache_directory.is_empty() {
            format!("cache_fluid_{session}")
        } else {
            self.cache_directory.clone()
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct FluidFlowSettings {
    pub flow_type: FluidFlowType,
    pub behavior: FluidFlowBehavior,
    pub density: f32,
    pub temperature: f32,
    pub fuel_amount: f32,
    pub velocity_factor: f32,
    pub use_initial_velocity: bool,
    pub initial_velocity: [f32; 3],
}
impl Default for FluidFlowSettings {
    fn default() -> Self {
        Self { flow_type: FluidFlowType::Smoke,
               behavior: FluidFlowBehavior::Inflow,
               density: 1.0, temperature: 1.0, fuel_amount: 1.0,
               velocity_factor: 1.0, use_initial_velocity: false,
               initial_velocity: [0.0; 3] }
    }
}
impl FluidFlowSettings {
    pub fn flow_type_set(&mut self, flow_type: FluidFlowType) {
        self.flow_type = flow_type;
    }
    pub fn flow_behavior_set(&mut self, behavior: FluidFlowBehavior) {
        self.behavior = behavior;
    }
    pub fn fields_sanitize(&mut self) {
        self.density = self.density.max(0.0);
        self.fuel_amount = self.fuel_amount.max(0.0);
        self.velocity_factor = self.velocity_factor.max(0.0);
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct FluidEffectorSettings {
    pub effector_type: FluidEffectorType,
    pub velocity_factor: f32,
    pub guide_alpha: f32,
    pub guide_beta: f32,
}
impl Default for FluidEffectorSettings {
    fn default() -> Self {
        Self { effector_type: FluidEffectorType::Collision,
               velocity_factor: 1.0, guide_alpha: 0.0, guide_beta: 0.0 }
    }
}
impl FluidEffectorSettings {
    pub fn effector_type_set(&mut self, effector_type: FluidEffectorType) {
        self.effector_type = effector_type;
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum FluidModifierData {
    Domain(Box<FluidDomainSettings>),
    Flow(FluidFlowSettings),
    Effector(FluidEffectorSettings),
}
impl FluidModifierData {
    pub fn create_type_data(kind: &str) -> Option<Self> {
        match kind {
            "domain" => Some(Self::Domain(Box::default())),
            "flow" => Some(Self::Flow(FluidFlowSettings::default())),
            "effector" => Some(Self::Effector(FluidEffectorSettings::default())),
            _ => None,
        }
    }
    pub fn copy(&self) -> Self { self.clone() }
    pub fn fields_sanitize(&mut self) {
        match self {
            Self::Domain(d) => d.fields_sanitize(),
            Self::Flow(f) => f.fields_sanitize(),
            Self::Effector(_) => {}
        }
    }
}

/// Trilinear velocity sample from a grid field (`BKE_fluid_get_velocity_at`
/// shape).
pub fn get_velocity_at(grid: &[[f32; 3]], dims: [usize; 3], point: [f32; 3]) -> [f32; 3] {
    let clamped = [0, 1, 2].map(|i| {
        point[i].clamp(0.0, (dims[i].saturating_sub(1)) as f32)
    });
    let base = [0, 1, 2].map(|i| clamped[i].floor() as usize);
    let frac = [0, 1, 2].map(|i| clamped[i] - base[i] as f32);
    let at = |x: usize, y: usize, z: usize| -> [f32; 3] {
        let x = x.min(dims[0].saturating_sub(1));
        let y = y.min(dims[1].saturating_sub(1));
        let z = z.min(dims[2].saturating_sub(1));
        grid.get((z * dims[1] + y) * dims[0] + x).copied().unwrap_or([0.0; 3])
    };
    let mut out = [0.0; 3];
    for dz in 0..2 { for dy in 0..2 { for dx in 0..2 {
        let weight = (if dx == 0 { 1.0 - frac[0] } else { frac[0] })
            * (if dy == 0 { 1.0 - frac[1] } else { frac[1] })
            * (if dz == 0 { 1.0 - frac[2] } else { frac[2] });
        let value = at(base[0] + dx, base[1] + dy, base[2] + dz);
        for c in 0..3 { out[c] += value[c] * weight; }
    } } }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fluid_settings() {
        let mut domain = FluidDomainSettings::default();
        domain.cache_startframe_set(10);
        domain.cache_endframe_set(5);
        assert_eq!(domain.cache_frame_end, 10);
        domain.domain_type_set(FluidDomainType::Liquid);
        assert!(domain.use_mesh);
        domain.resolution_max = 99999;
        domain.fields_sanitize();
        assert_eq!(domain.resolution_max, 4096);
        let grid = vec![[0.0; 3], [2.0, 0.0, 0.0]];
        let v = get_velocity_at(&grid, [2, 1, 1], [0.5, 0.0, 0.0]);
        assert_eq!(v, [1.0, 0.0, 0.0]);
    }
}

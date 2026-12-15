//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_effect.h`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! Force fields / effectors for particles and physics: field types,
/// falloff, effector weights, applying fields to points, and the
/// simulation debug-data store.
/// Omission: depsgraph relation building and surface-collision fields
/// beyond closest-point distance.
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_effect.h";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 283;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

pub type Vec3 = [f32; 3];
pub fn vadd(a: Vec3, b: Vec3) -> Vec3 { [a[0]+b[0], a[1]+b[1], a[2]+b[2]] }
pub fn vsub(a: Vec3, b: Vec3) -> Vec3 { [a[0]-b[0], a[1]-b[1], a[2]-b[2]] }
pub fn vscale(a: Vec3, s: f32) -> Vec3 { [a[0]*s, a[1]*s, a[2]*s] }
pub fn vlen(a: Vec3) -> f32 { (a[0]*a[0]+a[1]*a[1]+a[2]*a[2]).sqrt() }
pub fn vnorm(a: Vec3) -> Vec3 { let l = vlen(a); if l == 0.0 { a } else { vscale(a, 1.0/l) } }
pub fn vcross(a: Vec3, b: Vec3) -> Vec3 {
    [a[1]*b[2]-a[2]*b[1], a[2]*b[0]-a[0]*b[2], a[0]*b[1]-a[1]*b[0]]
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PFieldType {
    None, Force, Vortex, Magnetic, Harmonic, Charge, LennardJones,
    Wind, Guide, Texture, SmokeFlow, Turbulence, Drag, FluidFlow,
    Boid, CurveGuide, CurveForce,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PFieldFalloff { Sphere, Tube, Cone }

#[derive(Clone, Debug, PartialEq)]
pub struct PartDeflect {
    pub force: f32,
    pub power: f32,
    pub falloff: PFieldFalloff,
    pub max_distance: f32,
    pub min_distance: f32,
    pub radial_max: f32,
    pub radial_min: f32,
    pub use_max_distance: bool,
    pub use_min_distance: bool,
    pub use_radial_max: bool,
    pub use_radial_min: bool,
    pub noise: f32,
    pub seed: i32,
}
impl Default for PartDeflect {
    fn default() -> Self {
        Self { force: 1.0, power: 2.0, falloff: PFieldFalloff::Sphere,
               max_distance: 0.0, min_distance: 0.0, radial_max: 0.0,
               radial_min: 0.0, use_max_distance: false,
               use_min_distance: false, use_radial_max: false,
               use_radial_min: false, noise: 0.0, seed: 0 }
    }
}
/// Distance falloff factor in [0, 1] (`effector_falloff`).
pub fn effector_falloff(deflect: &PartDeflect, distance: f32, radial: f32) -> f32 {
    let mut factor = 1.0f32;
    if deflect.use_max_distance && distance > deflect.max_distance {
        return 0.0;
    }
    if deflect.use_min_distance && distance < deflect.min_distance {
        factor *= if deflect.min_distance > 0.0 {
            distance / deflect.min_distance
        } else { 0.0 };
    }
    if deflect.use_radial_max && radial > deflect.radial_max {
        return 0.0;
    }
    if deflect.use_radial_min && radial < deflect.radial_min {
        factor *= if deflect.radial_min > 0.0 { radial / deflect.radial_min } else { 0.0 };
    }
    factor.clamp(0.0, 1.0)
}

#[derive(Clone, Debug, PartialEq)]
pub struct EffectorData {
    pub object: u64,
    pub field_type: PFieldType,
    pub location: Vec3,
    pub direction: Vec3,
    pub deflect: PartDeflect,
    pub shape: i16,
    pub weight: f32,
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct EffectedPoint {
    pub location: Vec3,
    pub velocity: Vec3,
    pub mass: f32,
}
impl EffectedPoint {
    pub fn from_particle(location: Vec3, velocity: Vec3) -> Self {
        Self { location, velocity, mass: 1.0 }
    }
    pub fn from_loc(location: Vec3) -> Self {
        Self { location, velocity: [0.0; 3], mass: 1.0 }
    }
}

/// Force exerted by one effector on a point (`do_physical_effector`
/// for the analytic field types).
pub fn effector_force(effector: &EffectorData, point: &EffectedPoint) -> Vec3 {
    let delta = vsub(point.location, effector.location);
    let distance = vlen(delta);
    let radial = {
        let axis = vnorm(effector.direction);
        let along = delta[0]*axis[0] + delta[1]*axis[1] + delta[2]*axis[2];
        vlen(vsub(delta, vscale(axis, along)))
    };
    let falloff = effector_falloff(&effector.deflect, distance, radial);
    if falloff == 0.0 { return [0.0; 3]; }
    let strength = effector.deflect.force * effector.weight * falloff;
    let power_factor = if distance > f32::EPSILON {
        1.0 / distance.powf(effector.deflect.power - 1.0).max(f32::EPSILON)
    } else { 0.0 };
    match effector.field_type {
        PFieldType::None => [0.0; 3],
        PFieldType::Force | PFieldType::Charge => {
            vscale(vnorm(delta), strength * power_factor)
        }
        PFieldType::Wind | PFieldType::FluidFlow | PFieldType::Guide => {
            vscale(vnorm(effector.direction), strength)
        }
        PFieldType::Vortex => {
            let tangent = vnorm(vcross(vnorm(effector.direction), delta));
            vscale(tangent, strength * power_factor)
        }
        PFieldType::Magnetic => {
            let tangent = vnorm(vcross(point.velocity, vnorm(delta)));
            vscale(tangent, strength * power_factor)
        }
        PFieldType::Harmonic => vscale(delta, -strength),
        PFieldType::Drag => vscale(point.velocity, -strength),
        PFieldType::Turbulence => {
            // Deterministic pseudo-noise from position + seed.
            let s = effector.deflect.seed as f32;
            let n = [ (point.location[0] * 12.9898 + s).sin(),
                      (point.location[1] * 78.233 + s).sin(),
                      (point.location[2] * 37.719 + s).sin() ];
            vscale(n, strength)
        }
        PFieldType::LennardJones => {
            // Attractive far, repulsive near, zero at distance 1.
            let d = distance.max(0.01);
            let f = strength * (1.0 / d.powi(13) - 1.0 / d.powi(7));
            vscale(vnorm(delta), f.clamp(-100.0, 100.0))
        }
        _ => [0.0; 3],
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct EffectorWeights {
    pub weights: Vec<(PFieldType, f32)>,
    pub global_weight: f32,
}
impl EffectorWeights {
    pub fn new() -> Self { Self { weights: Vec::new(), global_weight: 1.0 } }
    pub fn add_weights(&mut self, field_type: PFieldType, weight: f32) {
        match self.weights.iter_mut().find(|(t, _)| *t == field_type) {
            Some(entry) => entry.1 = weight,
            None => self.weights.push((field_type, weight)),
        }
    }
    pub fn weight_for(&self, field_type: PFieldType) -> f32 {
        self.weights.iter().find(|(t, _)| *t == field_type)
            .map_or(1.0, |(_, w)| *w) * self.global_weight
    }
}

/// Apply all effectors to points, integrating velocity over `dt`.
pub fn effectors_apply(effectors: &[EffectorData], weights: &EffectorWeights,
                       points: &mut [EffectedPoint], dt: f32) {
    for point in points.iter_mut() {
        let mut force = [0.0; 3];
        for effector in effectors {
            let w = weights.weight_for(effector.field_type);
            if w == 0.0 { continue; }
            force = vadd(force, vscale(effector_force(effector, point), w));
        }
        let accel = vscale(force, 1.0 / point.mass.max(f32::EPSILON));
        point.velocity = vadd(point.velocity, vscale(accel, dt));
        point.location = vadd(point.location, vscale(point.velocity, dt));
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SimDebugElementType { Dot, Line, Vector, Text }
#[derive(Clone, Debug, PartialEq)]
pub struct SimDebugElement {
    pub element_type: SimDebugElementType,
    pub category: String,
    pub position: Vec3,
    pub position2: Vec3,
    pub color: [f32; 4],
    pub text: String,
}
#[derive(Clone, Debug, Default)]
pub struct SimDebugData {
    pub elements: Vec<SimDebugElement>,
    pub enabled: bool,
}
impl SimDebugData {
    pub fn set_enabled(&mut self, enabled: bool) { self.enabled = enabled; }
    pub fn get_enabled(&self) -> bool { self.enabled }
    pub fn add_element(&mut self, element: SimDebugElement) {
        if self.enabled { self.elements.push(element); }
    }
    pub fn clear(&mut self) { self.elements.clear(); }
    pub fn clear_category(&mut self, category: &str) {
        self.elements.retain(|e| e.category != category);
    }
    pub fn remove_element(&mut self, index: usize) -> bool {
        if index < self.elements.len() { self.elements.remove(index); true } else { false }
    }
}
pub fn sim_debug_data_hash(category: &str) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    for byte in category.bytes() {
        h ^= byte as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fields() {
        let wind = EffectorData {
            object: 1, field_type: PFieldType::Wind, location: [0.0; 3],
            direction: [1.0, 0.0, 0.0], deflect: PartDeflect::default(),
            shape: 0, weight: 2.0,
        };
        let mut points = vec![EffectedPoint::from_loc([0.0; 3])];
        effectors_apply(&[wind], &EffectorWeights::new(), &mut points, 0.5);
        assert!(points[0].location[0] > 0.0);
        let mut deflect = PartDeflect::default();
        deflect.use_max_distance = true;
        deflect.max_distance = 1.0;
        assert_eq!(effector_falloff(&deflect, 2.0, 0.0), 0.0);
        assert_eq!(effector_falloff(&deflect, 0.5, 0.0), 1.0);
    }
}

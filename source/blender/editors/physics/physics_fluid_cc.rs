//! Rust port of `source/blender/editors/physics/physics_fluid.cc` (stand-in types, no copied C++).
pub const ORIGINAL_PATH: &str = "source/blender/editors/physics/physics_fluid.cc";
pub const ORIGINAL_LINES: u32 = 866;
pub const STATUS: &str = "written-partial: Mantaflow solver/threaded job and cache file IO over stand-ins";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperatorDef { pub idname: &'static str, pub name: &'static str,
    pub description: &'static str, pub poll: &'static str, pub invoke: Option<&'static str>,
    pub flags: &'static [&'static str], pub props: &'static [&'static str] }

pub const OPERATORS: &[OperatorDef] = &[
    OperatorDef { idname: "FLUID_OT_bake_all", name: "Bake All", description: "Bake Entire Fluid Simulation",
        poll: "ED_operator_object_active_editable", invoke: Some("fluid_bake_invoke"),
        flags: &["OPTYPE_REGISTER"], props: &[] },
    OperatorDef { idname: "FLUID_OT_free_all", name: "Free All", description: "Free Entire Fluid Simulation",
        poll: "ED_operator_object_active_editable", invoke: None,
        flags: &["OPTYPE_REGISTER"], props: &[] },
    OperatorDef { idname: "FLUID_OT_bake_data", name: "Bake Data", description: "Bake Fluid Data",
        poll: "ED_operator_object_active_editable", invoke: Some("fluid_bake_invoke"),
        flags: &["OPTYPE_REGISTER"], props: &[] },
    OperatorDef { idname: "FLUID_OT_free_data", name: "Free Data", description: "Free Fluid Data",
        poll: "ED_operator_object_active_editable", invoke: None,
        flags: &["OPTYPE_REGISTER"], props: &[] },
    OperatorDef { idname: "FLUID_OT_bake_noise", name: "Bake Noise", description: "Bake Fluid Noise",
        poll: "ED_operator_object_active_editable", invoke: Some("fluid_bake_invoke"),
        flags: &["OPTYPE_REGISTER"], props: &[] },
    OperatorDef { idname: "FLUID_OT_free_noise", name: "Free Noise", description: "Free Fluid Noise",
        poll: "ED_operator_object_active_editable", invoke: None,
        flags: &["OPTYPE_REGISTER"], props: &[] },
    OperatorDef { idname: "FLUID_OT_bake_mesh", name: "Bake Mesh", description: "Bake Fluid Mesh",
        poll: "ED_operator_object_active_editable", invoke: Some("fluid_bake_invoke"),
        flags: &["OPTYPE_REGISTER"], props: &[] },
    OperatorDef { idname: "FLUID_OT_free_mesh", name: "Free Mesh", description: "Free Fluid Mesh",
        poll: "ED_operator_object_active_editable", invoke: None,
        flags: &["OPTYPE_REGISTER"], props: &[] },
    OperatorDef { idname: "FLUID_OT_bake_particles", name: "Bake Particles", description: "Bake Fluid Particles",
        poll: "ED_operator_object_active_editable", invoke: Some("fluid_bake_invoke"),
        flags: &["OPTYPE_REGISTER"], props: &[] },
    OperatorDef { idname: "FLUID_OT_free_particles", name: "Free Particles", description: "Free Fluid Particles",
        poll: "ED_operator_object_active_editable", invoke: None,
        flags: &["OPTYPE_REGISTER"], props: &[] },
    OperatorDef { idname: "FLUID_OT_bake_guides", name: "Bake Guides", description: "Bake Fluid Guiding",
        poll: "ED_operator_object_active_editable", invoke: Some("fluid_bake_invoke"),
        flags: &["OPTYPE_REGISTER"], props: &[] },
    OperatorDef { idname: "FLUID_OT_free_guides", name: "Free Guides", description: "Free Fluid Guiding",
        poll: "ED_operator_object_active_editable", invoke: None,
        flags: &["OPTYPE_REGISTER"], props: &[] },
    OperatorDef { idname: "FLUID_OT_pause_bake", name: "Pause Bake", description: "Pause fluid bake",
        poll: "ED_operator_object_active_editable", invoke: None,
        flags: &["OPTYPE_REGISTER"], props: &[] },
];
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FluidJobKind { BakeAll, FreeAll, BakeData, FreeData, BakeNoise, FreeNoise,
    BakeMesh, FreeMesh, BakeParticles, FreeParticles, BakeGuides, FreeGuides, Pause }
impl FluidJobKind {
    pub fn is_bake(self) -> bool { matches!(self, Self::BakeAll|Self::BakeData|Self::BakeNoise
        |Self::BakeMesh|Self::BakeParticles|Self::BakeGuides) }
    pub fn is_free(self) -> bool { matches!(self, Self::FreeAll|Self::FreeData|Self::FreeNoise
        |Self::FreeMesh|Self::FreeParticles|Self::FreeGuides) }
    pub fn from_idname(id: &str) -> Option<Self> { Some(match id {
        "FLUID_OT_bake_all" => Self::BakeAll, "FLUID_OT_free_all" => Self::FreeAll,
        "FLUID_OT_bake_data" => Self::BakeData, "FLUID_OT_free_data" => Self::FreeData,
        "FLUID_OT_bake_noise" => Self::BakeNoise, "FLUID_OT_free_noise" => Self::FreeNoise,
        "FLUID_OT_bake_mesh" => Self::BakeMesh, "FLUID_OT_free_mesh" => Self::FreeMesh,
        "FLUID_OT_bake_particles" => Self::BakeParticles, "FLUID_OT_free_particles" => Self::FreeParticles,
        "FLUID_OT_bake_guides" => Self::BakeGuides, "FLUID_OT_free_guides" => Self::FreeGuides,
        "FLUID_OT_pause_bake" => Self::Pause, _ => return None }) }
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FluidCache { pub data: bool, pub noise: bool, pub mesh: bool,
    pub particles: bool, pub guides: bool }
impl FluidCache {
    pub fn set_all(&mut self, v: bool) { *self = FluidCache { data:v, noise:v, mesh:v, particles:v, guides:v }; }
    pub fn any_baked(&self) -> bool { self.data || self.noise || self.mesh || self.particles || self.guides }
}
#[derive(Clone, Debug, Default)]
pub struct FluidDomain { pub cache_directory: String, pub cache: FluidCache,
    pub bake_paused: bool, pub baking: bool, pub frame_start: i32, pub frame_end: i32 }
pub fn fluid_validate_paths(domain: &FluidDomain) -> Result<(), &'static str> {
    if domain.cache_directory.is_empty() { Err("No cache directory set") } else { Ok(()) } }
#[derive(Clone, Debug)]
pub struct FluidJob { pub kind: FluidJobKind, pub progress: f32, pub stop: bool, pub frames_done: i32 }
impl FluidJob {
    pub fn new(kind: FluidJobKind) -> Self { FluidJob { kind, progress: 0.0, stop: false, frames_done: 0 } }
    pub fn step(&mut self, total_frames: i32) -> f32 {
        if !self.stop && self.frames_done < total_frames { self.frames_done += 1; }
        self.progress = if total_frames > 0 { self.frames_done as f32 / total_frames as f32 } else { 1.0 };
        self.progress }
}
fn apply(domain: &mut FluidDomain, kind: FluidJobKind, value: bool) {
    match kind { FluidJobKind::BakeAll | FluidJobKind::FreeAll => domain.cache.set_all(value),
        FluidJobKind::BakeData | FluidJobKind::FreeData => domain.cache.data = value,
        FluidJobKind::BakeNoise | FluidJobKind::FreeNoise => domain.cache.noise = value,
        FluidJobKind::BakeMesh | FluidJobKind::FreeMesh => domain.cache.mesh = value,
        FluidJobKind::BakeParticles | FluidJobKind::FreeParticles => domain.cache.particles = value,
        FluidJobKind::BakeGuides | FluidJobKind::FreeGuides => domain.cache.guides = value,
        FluidJobKind::Pause => {} } }
pub fn fluid_bake_exec(domain: &mut FluidDomain, kind: FluidJobKind) -> Result<(), &'static str> {
    fluid_validate_paths(domain)?; domain.baking = true; domain.bake_paused = false;
    apply(domain, kind, true); domain.baking = false; Ok(()) }
pub fn fluid_free_exec(domain: &mut FluidDomain, kind: FluidJobKind) {
    apply(domain, kind, false); }
pub fn fluid_pause_exec(domain: &mut FluidDomain) { domain.bake_paused = !domain.bake_paused; }
#[cfg(test)] mod tests { use super::*;
    #[test] fn bake_free() { let mut d = FluidDomain { cache_directory: "/tmp/fluid".into(), ..Default::default() };
        fluid_bake_exec(&mut d, FluidJobKind::BakeAll).unwrap(); assert!(d.cache.any_baked());
        fluid_free_exec(&mut d, FluidJobKind::FreeMesh); assert!(!d.cache.mesh && d.cache.data);
        assert_eq!(FluidJobKind::from_idname("FLUID_OT_pause_bake"), Some(FluidJobKind::Pause)); } }

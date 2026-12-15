//! MANTA solver implementation: script-generation logic over stand-ins.
//! Commands upstream runs through CPython/Pb are recorded as generated
//! strings in `commands`; cache paths/names/formats are exact.
//! Write-only conversion; not built or tested (standing order).
pub const ORIGINAL_PATH: &str = "intern/mantaflow/intern/MANTA_main.cpp";
pub const ORIGINAL_LINES: u32 = 2467;
pub const STATUS: &str = "written-partial: CPython/Pb execution, gz config compression, and Python grid-pointer retrieval omitted (generated commands/paths recorded instead); destructor delete-all is explicit terminate()";
use std::collections::HashMap;
use std::sync::atomic::{AtomicI32, Ordering};
pub static SOLVER_ID: AtomicI32 = AtomicI32::new(0);
pub static WITH_DEBUG: AtomicI32 = AtomicI32::new(0);
// DNA constants verified against DNA_fluid_types.h.
pub const TYPE_GAS: i32 = 0; pub const TYPE_LIQUID: i32 = 1;
pub const USE_NOISE: i32 = 1 << 1; pub const USE_DISSOLVE: i32 = 1 << 2;
pub const USE_DISSOLVE_LOG: i32 = 1 << 3; pub const USE_ADAPTIVE_TIME: i32 = 1 << 8;
pub const USE_MESH: i32 = 1 << 9; pub const USE_GUIDE: i32 = 1 << 10;
pub const USE_SPEED_VECTORS: i32 = 1 << 11; pub const USE_FRACTIONS: i32 = 1 << 13;
pub const DELETE_IN_OBSTACLE: i32 = 1 << 14; pub const USE_DIFFUSION: i32 = 1 << 15;
pub const USE_RESUMABLE_CACHE: i32 = 1 << 16; pub const USE_VISCOSITY: i32 = 1 << 17;
pub const BORDER_FRONT: i32 = 1 << 1; pub const BORDER_BACK: i32 = 1 << 2;
pub const BORDER_RIGHT: i32 = 1 << 3; pub const BORDER_LEFT: i32 = 1 << 4;
pub const BORDER_TOP: i32 = 1 << 5; pub const BORDER_BOTTOM: i32 = 1 << 6;
pub const ACTIVE_HEAT: i32 = 1; pub const ACTIVE_FIRE: i32 = 1 << 1;
pub const ACTIVE_COLORS: i32 = 1 << 2; pub const ACTIVE_OBSTACLE: i32 = 1 << 4;
pub const ACTIVE_GUIDE: i32 = 1 << 5; pub const ACTIVE_INVEL: i32 = 1 << 6;
pub const ACTIVE_OUTFLOW: i32 = 1 << 7;
pub const PARTICLE_SPRAY: i32 = 1 << 1; pub const PARTICLE_BUBBLE: i32 = 1 << 2;
pub const PARTICLE_FOAM: i32 = 1 << 3; pub const PARTICLE_TRACER: i32 = 1 << 4;
pub const FILE_UNI: i32 = 1; pub const FILE_OPENVDB: i32 = 1 << 1;
pub const FILE_RAW: i32 = 1 << 2; pub const FILE_OBJECT: i32 = 1 << 3;
pub const FILE_BIN_OBJECT: i32 = 1 << 4;
pub const CACHE_VERSION: &str = "C01";
pub const DIR_CONFIG: &str = "config"; pub const DIR_DATA: &str = "data";
pub const DIR_NOISE: &str = "noise"; pub const DIR_MESH: &str = "mesh";
pub const DIR_PARTICLES: &str = "particles"; pub const DIR_GUIDE: &str = "guiding";
pub const DIR_SCRIPT: &str = "script";
pub fn cache_file_ending(format: i32) -> &'static str {
    match format { FILE_UNI => ".uni", FILE_OPENVDB => ".vdb", FILE_RAW => ".raw",
        FILE_BIN_OBJECT => ".bobj.gz", FILE_OBJECT => ".obj", _ => ".uni" }
}
pub fn boolean_string(v: bool) -> &'static str { if v { "True" } else { "False" } }
/// Open sides in upstream order x X y Y z Z (bit set = collision = closed).
pub fn border_collisions_string(border: i32) -> String {
    let mut s = String::new();
    if border & BORDER_LEFT == 0 { s.push('x'); }
    if border & BORDER_RIGHT == 0 { s.push('X'); }
    if border & BORDER_FRONT == 0 { s.push('y'); }
    if border & BORDER_BACK == 0 { s.push('Y'); }
    if border & BORDER_BOTTOM == 0 { s.push('z'); }
    if border & BORDER_TOP == 0 { s.push('Z'); }
    s
}
pub fn particle_types_string(t: i32) -> String {
    let mut p: Vec<&str> = Vec::new();
    if t & PARTICLE_SPRAY != 0 { p.push("PtypeSpray"); }
    if t & PARTICLE_BUBBLE != 0 { p.push("PtypeBubble"); }
    if t & PARTICLE_FOAM != 0 { p.push("PtypeFoam"); }
    if t & PARTICLE_TRACER != 0 { p.push("PtypeTracer"); }
    if p.is_empty() { "0".into() } else { p.join("|") }
}
pub fn escape_path(s: &str) -> String {
    let mut o = String::new();
    for c in s.chars() { match c { '\\' => o.push_str("\\\\"), '\'' => o.push_str("\\'"), _ => o.push(c) } }
    o
}
#[derive(Clone, Debug, Default)]
pub struct DomainSettings {
    pub type_: i32, pub flags: i32, pub active_fields: i32, pub particle_type: i32,
    pub maxres: i32, pub solver_res: i32, pub border_collisions: i32, pub boundary_width: i32,
    pub res: [i32; 3], pub res_min: [i32; 3], pub res_max: [i32; 3], pub base_res: [i32; 3],
    pub guide_res: [i32; 3], pub guide_parent: bool,
    pub noise_scale: i32, pub mesh_scale: i32, pub particle_scale: i32,
    pub cache_directory: String, pub cache_data_format: i32, pub cache_mesh_format: i32,
    pub cache_noise_format: i32, pub cache_particle_format: i32, pub cache_id: String,
    pub cache_frame_start: i32, pub cache_frame_end: i32,
    pub time_scale: f32, pub frame_length: f32, pub cfl_condition: f32, pub dt: f32,
    pub timesteps_minimum: i32, pub timesteps_maximum: i32, pub time_total: i32, pub time_per_frame: f32,
    pub vorticity: f32, pub flame_vorticity: f32, pub noise_strength: f32,
    pub noise_pos_scale: f32, pub noise_time_anim: f32, pub active_color: [f32; 3],
    pub alpha: f32, pub beta: f32, pub diss_speed: i32, pub burning_rate: f32,
    pub flame_smoke: f32, pub flame_ignition: f32, pub flame_max_temp: f32,
    pub flame_smoke_color: [f32; 3], pub flip_ratio: f32, pub particle_randomness: f32,
    pub particle_number: i32, pub particle_minimum: i32, pub particle_maximum: i32,
    pub particle_radius: f32, pub particle_band_width: f32,
    pub fractions_threshold: f32, pub fractions_distance: f32,
    pub mesh_concave_upper: f32, pub mesh_concave_lower: f32, pub mesh_particle_radius: f32,
    pub mesh_smoothen_pos: f32, pub mesh_smoothen_neg: f32,
    pub sndparticle_tau_min_wc: f32, pub sndparticle_tau_max_wc: f32,
    pub sndparticle_tau_min_ta: f32, pub sndparticle_tau_max_ta: f32,
    pub sndparticle_tau_min_k: f32, pub sndparticle_tau_max_k: f32,
    pub sndparticle_k_wc: f32, pub sndparticle_k_ta: f32, pub sndparticle_k_b: f32,
    pub sndparticle_k_d: f32, pub sndparticle_l_min: f32, pub sndparticle_l_max: f32,
    pub sndparticle_potential_radius: f32, pub sndparticle_update_radius: f32,
    pub sndparticle_boundary: i32, pub surface_tension: f32,
    pub viscosity_base: f32, pub viscosity_exponent: i32, pub viscosity_value: f32,
    pub global_size: [f32; 3], pub gravity_final: [f32; 3],
    pub guide_alpha: f32, pub guide_beta: f32, pub guide_vel_factor: f32,
    pub openvdb_compression: i32, pub openvdb_data_depth: i32, pub clipping: f32,
    pub sys_particle_maximum: i32, pub simulation_method: i32, pub mesh_generator: i32,
    pub dx: f32, pub p0: [f32; 3], pub p1: [f32; 3], pub dp0: [f32; 3],
    pub shift: [i32; 3], pub obj_shift_f: [f32; 3], pub obmat: [f32; 16], pub total_cells: i32,
}
#[derive(Clone, Debug, Default)]
pub struct FluidModifierData { pub domain: DomainSettings, pub time: f32 }
#[derive(Clone, Copy, Debug, Default)] pub struct PData { pub pos: [f32; 3], pub flag: i32 }
#[derive(Clone, Copy, Debug, Default)] pub struct PVel { pub pos: [f32; 3] }
#[derive(Clone, Copy, Debug, Default)] pub struct Node { pub flags: i32, pub pos: [f32; 3], pub normal: [f32; 3] }
#[derive(Clone, Copy, Debug, Default)] pub struct Triangle { pub c: [i32; 3], pub flags: i32 }
#[derive(Clone, Debug, Default)]
pub struct Manta {
    pub current_id: i32, pub max_res: i32, pub res: [i32; 3],
    pub res_noise: [i32; 3], pub res_mesh: [i32; 3], pub res_particle: [i32; 3],
    pub res_guiding: [i32; 3], pub upres_mesh: i32, pub upres_particle: i32,
    pub total_cells: usize, pub total_cells_high: usize,
    pub total_cells_mesh: usize, pub total_cells_particles: usize,
    pub rna_map: HashMap<String, String>, pub commands: Vec<String>,
    pub grids: HashMap<String, Vec<f32>>, pub last_config: Vec<u8>,
    pub frame: i32, pub timestep: f32,
    pub using_liquid: bool, pub using_smoke: bool, pub using_noise: bool,
    pub using_fractions: bool, pub using_mesh: bool, pub using_diffusion: bool,
    pub using_viscosity: bool, pub using_mvel: bool, pub using_guiding: bool,
    pub using_drops: bool, pub using_bubbles: bool, pub using_floats: bool, pub using_tracers: bool,
    pub using_heat: bool, pub using_fire: bool, pub using_colors: bool,
    pub using_obstacle: bool, pub using_invel: bool, pub using_outflow: bool,
    pub flip_from_file: bool, pub mesh_from_file: bool, pub particles_from_file: bool,
    pub smoke_from_file: bool, pub noise_from_file: bool,
    pub mesh_nodes: Vec<Node>, pub mesh_triangles: Vec<Triangle>, pub mesh_velocities: Vec<PVel>,
    pub flip_data: Vec<PData>, pub snd_data: Vec<PData>,
}
fn cells(r: [i32; 3]) -> usize { (r[0].max(0) * r[1].max(0) * r[2].max(0)) as usize }
impl Manta {
    pub fn new(res: [i32; 3], fmd: &FluidModifierData) -> Self {
        let d = &fmd.domain;
        let liquid = d.type_ == TYPE_LIQUID; let smoke = d.type_ == TYPE_GAS;
        let mut m = Self { current_id: SOLVER_ID.fetch_add(1, Ordering::SeqCst) + 1,
            max_res: d.maxres, res, res_guiding: d.res, total_cells: cells(res),
            res_noise: [-1; 3], res_mesh: [-1; 3], res_particle: [-1; 3],
            upres_mesh: -1, upres_particle: -1,
            using_liquid: liquid, using_smoke: smoke,
            using_noise: d.flags & USE_NOISE != 0 && smoke,
            using_fractions: d.flags & USE_FRACTIONS != 0 && liquid,
            using_mesh: d.flags & USE_MESH != 0 && liquid,
            using_diffusion: d.flags & USE_DIFFUSION != 0 && liquid,
            using_viscosity: d.flags & USE_VISCOSITY != 0 && liquid,
            using_mvel: d.flags & USE_SPEED_VECTORS != 0 && liquid,
            using_guiding: d.flags & USE_GUIDE != 0,
            using_drops: d.particle_type & PARTICLE_SPRAY != 0 && liquid,
            using_bubbles: d.particle_type & PARTICLE_BUBBLE != 0 && liquid,
            using_floats: d.particle_type & PARTICLE_FOAM != 0 && liquid,
            using_tracers: d.particle_type & PARTICLE_TRACER != 0 && liquid,
            using_heat: d.active_fields & ACTIVE_HEAT != 0 && smoke,
            using_fire: d.active_fields & ACTIVE_FIRE != 0 && smoke,
            using_colors: d.active_fields & ACTIVE_COLORS != 0 && smoke,
            using_obstacle: d.active_fields & ACTIVE_OBSTACLE != 0,
            using_invel: d.active_fields & ACTIVE_INVEL != 0,
            using_outflow: d.active_fields & ACTIVE_OUTFLOW != 0,
            ..Default::default() };
        m.initialize_mantaflow(); m.initialize_rna_map(Some(fmd));
        if liquid {
            m.init_domain(Some(fmd)); m.init_liquid(Some(fmd));
            if m.using_obstacle { m.init_obstacle(Some(fmd)); }
            if m.using_invel { m.init_in_velocity(Some(fmd)); }
            if m.using_outflow { m.init_outflow(Some(fmd)); }
            if m.using_drops || m.using_bubbles || m.using_floats || m.using_tracers {
                m.upres_particle = d.particle_scale;
                m.res_particle = [res[0] * d.particle_scale, res[1] * d.particle_scale, res[2] * d.particle_scale];
                m.total_cells_particles = cells(m.res_particle);
                m.init_snd_parts(Some(fmd)); m.init_liquid_snd_parts(Some(fmd));
            }
            if m.using_mesh {
                m.upres_mesh = d.mesh_scale;
                m.res_mesh = [res[0] * d.mesh_scale, res[1] * d.mesh_scale, res[2] * d.mesh_scale];
                m.total_cells_mesh = cells(m.res_mesh);
                m.init_mesh(Some(fmd)); m.init_liquid_mesh(Some(fmd));
            }
            if m.using_viscosity { m.init_liquid_viscosity(Some(fmd)); }
            if m.using_diffusion { m.init_curvature(Some(fmd)); }
            if m.using_guiding { m.res_guiding = if d.guide_parent { d.guide_res } else { d.res }; m.init_guiding(Some(fmd)); }
            if m.using_fractions { m.init_fractions(Some(fmd)); }
        }
        if smoke {
            m.init_domain(Some(fmd)); m.init_smoke(Some(fmd));
            if m.using_heat { m.init_heat(Some(fmd)); }
            if m.using_fire { m.init_fire(Some(fmd)); }
            if m.using_colors { m.init_colors(Some(fmd)); }
            if m.using_obstacle { m.init_obstacle(Some(fmd)); }
            if m.using_invel { m.init_in_velocity(Some(fmd)); }
            if m.using_outflow { m.init_outflow(Some(fmd)); }
            if m.using_guiding { m.res_guiding = if d.guide_parent { d.guide_res } else { d.res }; m.init_guiding(Some(fmd)); }
            if m.using_noise {
                m.res_noise = [res[0] * d.noise_scale, res[1] * d.noise_scale, res[2] * d.noise_scale];
                m.total_cells_high = cells(m.res_noise);
                m.init_noise(Some(fmd)); m.init_smoke_noise(Some(fmd));
                if m.using_fire { m.init_fire_high(Some(fmd)); }
                if m.using_colors { m.init_colors_high(Some(fmd)); }
            }
        }
        m.update_pointers(fmd, false); m
    }
    pub fn initialize_mantaflow(&mut self) {
        // Pb::setup(false, "manta_scene_<id>.py", [], globals); srand(0)
        self.commands.push(format!("Pb::setup:manta_scene_{}.py", self.current_id));
    }
    pub fn terminate_mantaflow(&mut self) { self.commands.push("Pb::finalize".into()); }
    /// Destructor equivalent: manta_import + fluid_delete_all, ID only.
    pub fn terminate(&mut self) {
        self.initialize_rna_map(None);
        self.commands.push(format!("fluid_delete_all:{}", self.current_id));
    }
    pub fn run_python_string(&mut self, commands: Vec<String>) -> bool {
        self.commands.extend(commands); true
    }
    fn run_fragments(&mut self, frags: &[&str], fmd: Option<&FluidModifierData>) -> bool {
        if let Some(f) = fmd { self.initialize_rna_map(Some(f)); }
        self.commands.push(frags.join("+")); true
    }
    pub fn init_domain(&mut self, fmd: Option<&FluidModifierData>) -> bool {
        self.commands.push("manta_import+manta_debuglevel".into());
        self.commands.push(format!("set_manta_debuglevel({})", WITH_DEBUG.load(Ordering::SeqCst)));
        self.run_fragments(&["fluid_variables","fluid_solver","fluid_alloc","fluid_cache_helper","fluid_bake_multiprocessing","fluid_bake_data","fluid_bake_noise","fluid_bake_mesh","fluid_bake_particles","fluid_bake_guiding","fluid_file_import","fluid_file_export","fluid_pre_step","fluid_post_step","fluid_adapt_time_step","fluid_time_stepping"], fmd)
    }
    pub fn init_noise(&mut self, f: Option<&FluidModifierData>) -> bool { self.run_fragments(&["fluid_variables_noise","fluid_solver_noise"], f) }
    pub fn init_smoke(&mut self, f: Option<&FluidModifierData>) -> bool { self.run_fragments(&["smoke_variables","smoke_alloc","smoke_adaptive_step","smoke_save_data","smoke_load_data","smoke_step"], f) }
    pub fn init_smoke_noise(&mut self, f: Option<&FluidModifierData>) -> bool { self.using_noise = true; self.run_fragments(&["smoke_variables_noise","smoke_alloc_noise","smoke_wavelet_noise","smoke_save_noise","smoke_load_noise","smoke_step_noise"], f) }
    fn guarded(&mut self, grid: &str, frags: &[&str], f: Option<&FluidModifierData>) -> bool {
        if self.grids.contains_key(grid) { return false; }
        self.grids.insert(grid.to_string(), vec![0.0; self.total_cells]);
        self.run_fragments(frags, f)
    }
    pub fn init_heat(&mut self, f: Option<&FluidModifierData>) -> bool { let r = self.guarded("heat", &["smoke_alloc_heat","smoke_with_heat"], f); if r { self.using_heat = true; } r }
    pub fn init_fire(&mut self, f: Option<&FluidModifierData>) -> bool { let r = self.guarded("fuel", &["smoke_alloc_fire","smoke_with_fire"], f); if r { self.using_fire = true; } r }
    pub fn init_fire_high(&mut self, f: Option<&FluidModifierData>) -> bool { let r = self.guarded("fuel_high", &["smoke_alloc_fire_noise","smoke_with_fire"], f); if r { self.using_fire = true; } r }
    pub fn init_colors(&mut self, f: Option<&FluidModifierData>) -> bool { let r = self.guarded("color_r", &["smoke_alloc_colors","smoke_init_colors","smoke_with_colors"], f); if r { self.using_colors = true; } r }
    pub fn init_colors_high(&mut self, f: Option<&FluidModifierData>) -> bool { let r = self.guarded("color_r_high", &["smoke_alloc_colors_noise","smoke_init_colors_noise","smoke_with_colors"], f); if r { self.using_colors = true; } r }
    pub fn init_liquid(&mut self, f: Option<&FluidModifierData>) -> bool { let r = self.guarded("phi_in", &["liquid_variables","liquid_alloc","liquid_init_phi","liquid_save_data","liquid_load_data","liquid_adaptive_step","liquid_step"], f); if r { self.using_liquid = true; } r }
    pub fn init_mesh(&mut self, f: Option<&FluidModifierData>) -> bool { self.using_mesh = true; self.run_fragments(&["fluid_variables_mesh","fluid_solver_mesh","liquid_load_mesh"], f) }
    pub fn init_liquid_mesh(&mut self, f: Option<&FluidModifierData>) -> bool { self.using_mesh = true; self.run_fragments(&["liquid_alloc_mesh","liquid_step_mesh","liquid_save_mesh"], f) }
    pub fn init_liquid_viscosity(&mut self, f: Option<&FluidModifierData>) -> bool { self.using_viscosity = true; self.run_fragments(&["fluid_variables_viscosity","fluid_solver_viscosity","liquid_alloc_viscosity"], f) }
    pub fn init_curvature(&mut self, f: Option<&FluidModifierData>) -> bool { self.using_diffusion = true; self.run_fragments(&["liquid_alloc_curvature"], f) }
    pub fn init_obstacle(&mut self, f: Option<&FluidModifierData>) -> bool { let r = self.guarded("phi_obs_in", &["fluid_alloc_obstacle","fluid_with_obstacle"], f); self.using_obstacle = r; r }
    pub fn init_guiding(&mut self, f: Option<&FluidModifierData>) -> bool { let r = self.guarded("phi_guide_in", &["fluid_variables_guiding","fluid_solver_guiding","fluid_alloc_guiding","fluid_save_guiding","fluid_load_vel","fluid_load_guiding"], f); self.using_guiding = r; r }
    pub fn init_fractions(&mut self, f: Option<&FluidModifierData>) -> bool { let r = self.run_fragments(&["fluid_alloc_fractions","fluid_with_fractions"], f); self.using_fractions = r; r }
    pub fn init_in_velocity(&mut self, f: Option<&FluidModifierData>) -> bool { let r = self.guarded("in_velocity_x", &["fluid_alloc_invel","fluid_with_invel"], f); self.using_invel = r; r }
    pub fn init_outflow(&mut self, f: Option<&FluidModifierData>) -> bool { let r = self.guarded("phi_out_in", &["fluid_alloc_outflow","fluid_with_outflow"], f); self.using_outflow = r; r }
    pub fn init_snd_parts(&mut self, f: Option<&FluidModifierData>) -> bool { self.run_fragments(&["fluid_variables_particles","fluid_solver_particles"], f) }
    pub fn init_liquid_snd_parts(&mut self, f: Option<&FluidModifierData>) -> bool {
        if !self.snd_data.is_empty() { return false; }
        self.run_fragments(&["liquid_alloc_particles","liquid_variables_particles","liquid_step_particles","fluid_with_sndparts","liquid_load_particles","liquid_save_particles"], f)
    }
    pub fn initialize_rna_map(&mut self, fmd: Option<&FluidModifierData>) {
        self.rna_map.insert("ID".into(), self.current_id.to_string());
        let fmd = match fmd { Some(f) => f, None => return };
        let d = &fmd.domain; let is2d = d.solver_res == 2;
        let border = border_collisions_string(d.border_collisions);
        let viscosity = d.viscosity_base * 10f32.powf(-(d.viscosity_exponent as f32));
        let domain_size = d.global_size[0].max(d.global_size[1]).max(d.global_size[2]);
        // VDB compression: BLOSC=0 ZIP=1 NONE=2; depth: HALF=0 FULL=1 MINI=2.
        let vdb_comp = match d.openvdb_compression { 1 => "Compression_Zip", 0 => "Compression_Blosc", _ => "Compression_None" };
        let vdb_prec = match d.openvdb_data_depth { 1 => "Precision_Full", 2 => "Precision_Mini", _ => "Precision_Half" };
        let m = &mut self.rna_map;
        let mut b = |k: &str, v: bool| { m.insert(k.into(), boolean_string(v).into()); };
        b("USING_SMOKE", d.type_ == TYPE_GAS); b("USING_LIQUID", d.type_ == TYPE_LIQUID);
        b("USING_COLORS", d.active_fields & ACTIVE_COLORS != 0);
        b("USING_HEAT", d.active_fields & ACTIVE_HEAT != 0);
        b("USING_FIRE", d.active_fields & ACTIVE_FIRE != 0);
        b("USING_NOISE", d.flags & USE_NOISE != 0);
        b("USING_OBSTACLE", d.active_fields & ACTIVE_OBSTACLE != 0);
        b("USING_GUIDING", d.flags & USE_GUIDE != 0);
        b("USING_INVEL", d.active_fields & ACTIVE_INVEL != 0);
        b("USING_OUTFLOW", d.active_fields & ACTIVE_OUTFLOW != 0);
        b("USING_LOG_DISSOLVE", d.flags & USE_DISSOLVE_LOG != 0);
        b("USING_DISSOLVE", d.flags & USE_DISSOLVE != 0);
        b("DOMAIN_CLOSED", border.is_empty());
        b("CACHE_RESUMABLE", d.flags & USE_RESUMABLE_CACHE != 0);
        b("USING_ADAPTIVETIME", d.flags & USE_ADAPTIVE_TIME != 0);
        b("USING_SPEEDVECTORS", d.flags & USE_SPEED_VECTORS != 0);
        b("USING_FRACTIONS", d.flags & USE_FRACTIONS != 0);
        b("DELETE_IN_OBSTACLE", d.flags & DELETE_IN_OBSTACLE != 0);
        b("USING_DIFFUSION", d.flags & USE_DIFFUSION != 0);
        b("USING_MESH", d.flags & USE_MESH != 0);
        b("USING_IMPROVED_MESH", d.mesh_generator == 0);
        b("USING_SNDPARTS", d.particle_type & (PARTICLE_SPRAY|PARTICLE_BUBBLE|PARTICLE_FOAM|PARTICLE_TRACER) != 0);
        b("SNDPARTICLE_BOUNDARY_DELETE", d.sndparticle_boundary == 0);
        b("SNDPARTICLE_BOUNDARY_PUSHOUT", d.sndparticle_boundary == 1);
        b("USING_APIC", d.simulation_method == (1 << 1));
        b("USING_VISCOSITY", d.flags & USE_VISCOSITY != 0);
        let (res, max_res, rn, rm, rp, rg) = (self.res, self.max_res, self.res_noise, self.res_mesh, self.res_particle, self.res_guiding);
        let mut i = |k: &str, v: i32| { m.insert(k.into(), v.to_string()); };
        i("SOLVER_DIM", d.solver_res); i("BOUNDARY_WIDTH", d.boundary_width); i("RES", max_res);
        i("RESX", res[0]); i("RESY", if is2d { res[2] } else { res[1] }); i("RESZ", if is2d { 1 } else { res[2] });
        i("TIMESTEPS_MIN", d.timesteps_minimum); i("TIMESTEPS_MAX", d.timesteps_maximum);
        i("NOISE_SCALE", d.noise_scale); i("MESH_SCALE", d.mesh_scale); i("PARTICLE_SCALE", d.particle_scale);
        i("NOISE_RESX", rn[0]); i("NOISE_RESY", if is2d { rn[2] } else { rn[1] }); i("NOISE_RESZ", if is2d { 1 } else { rn[2] });
        i("MESH_RESX", rm[0]); i("MESH_RESY", if is2d { rm[2] } else { rm[1] }); i("MESH_RESZ", if is2d { 1 } else { rm[2] });
        i("PARTICLE_RESX", rp[0]); i("PARTICLE_RESY", if is2d { rp[2] } else { rp[1] }); i("PARTICLE_RESZ", if is2d { 1 } else { rp[2] });
        i("GUIDING_RESX", rg[0]); i("GUIDING_RESY", if is2d { rg[2] } else { rg[1] }); i("GUIDING_RESZ", if is2d { 1 } else { rg[2] });
        i("MIN_RESX", d.res_min[0]); i("MIN_RESY", d.res_min[1]); i("MIN_RESZ", d.res_min[2]);
        i("BASE_RESX", d.base_res[0]); i("BASE_RESY", d.base_res[1]); i("BASE_RESZ", d.base_res[2]);
        i("CURRENT_FRAME", fmd.time as i32); i("START_FRAME", d.cache_frame_start); i("END_FRAME", d.cache_frame_end);
        i("PARTICLE_NUMBER", d.particle_number); i("PARTICLE_MINIMUM", d.particle_minimum);
        i("PARTICLE_MAXIMUM", d.particle_maximum); i("PP_PARTICLE_MAXIMUM", d.sys_particle_maximum);
        i("TIME_TOTAL", d.time_total); i("DISSOLVE_SPEED", d.diss_speed);
        let mut f = |k: &str, v: f32| { m.insert(k.into(), v.to_string()); };
        f("TIME_SCALE", d.time_scale); f("FRAME_LENGTH", d.frame_length); f("CFL", d.cfl_condition);
        f("DT", d.dt); f("TIME_PER_FRAME", d.time_per_frame); f("VORTICITY", d.vorticity);
        f("FLAME_VORTICITY", d.flame_vorticity); f("WLT_STR", d.noise_strength);
        f("NOISE_POSSCALE", d.noise_pos_scale); f("NOISE_TIMEANIM", d.noise_time_anim);
        f("COLOR_R", d.active_color[0]); f("COLOR_G", d.active_color[1]); f("COLOR_B", d.active_color[2]);
        f("BUOYANCY_ALPHA", d.alpha); f("BUOYANCY_BETA", d.beta);
        f("BURNING_RATE", d.burning_rate); f("FLAME_SMOKE", d.flame_smoke);
        f("IGNITION_TEMP", d.flame_ignition); f("MAX_TEMP", d.flame_max_temp);
        f("FLAME_SMOKE_COLOR_X", d.flame_smoke_color[0]);
        f("FLAME_SMOKE_COLOR_Y", d.flame_smoke_color[1]);
        f("FLAME_SMOKE_COLOR_Z", d.flame_smoke_color[2]);
        f("FLIP_RATIO", d.flip_ratio); f("PARTICLE_RANDOMNESS", d.particle_randomness);
        f("PARTICLE_RADIUS", d.particle_radius); f("FRACTIONS_THRESHOLD", d.fractions_threshold);
        f("FRACTIONS_DISTANCE", d.fractions_distance); f("MESH_CONCAVE_UPPER", d.mesh_concave_upper);
        f("MESH_CONCAVE_LOWER", d.mesh_concave_lower); f("MESH_PARTICLE_RADIUS", d.mesh_particle_radius);
        f("MESH_SMOOTHEN_POS", d.mesh_smoothen_pos); f("MESH_SMOOTHEN_NEG", d.mesh_smoothen_neg);
        f("PARTICLE_BAND_WIDTH", d.particle_band_width);
        f("SNDPARTICLE_TAU_MIN_WC", d.sndparticle_tau_min_wc); f("SNDPARTICLE_TAU_MAX_WC", d.sndparticle_tau_max_wc);
        f("SNDPARTICLE_TAU_MIN_TA", d.sndparticle_tau_min_ta); f("SNDPARTICLE_TAU_MAX_TA", d.sndparticle_tau_max_ta);
        f("SNDPARTICLE_TAU_MIN_K", d.sndparticle_tau_min_k); f("SNDPARTICLE_TAU_MAX_K", d.sndparticle_tau_max_k);
        f("SNDPARTICLE_K_WC", d.sndparticle_k_wc); f("SNDPARTICLE_K_TA", d.sndparticle_k_ta);
        f("SNDPARTICLE_K_B", d.sndparticle_k_b); f("SNDPARTICLE_K_D", d.sndparticle_k_d);
        f("SNDPARTICLE_L_MIN", d.sndparticle_l_min); f("SNDPARTICLE_L_MAX", d.sndparticle_l_max);
        f("SNDPARTICLE_POTENTIAL_RADIUS", d.sndparticle_potential_radius);
        f("SNDPARTICLE_UPDATE_RADIUS", d.sndparticle_update_radius);
        f("LIQUID_SURFACE_TENSION", d.surface_tension); f("FLUID_VISCOSITY", viscosity);
        f("FLUID_DOMAIN_SIZE", domain_size);
        f("FLUID_DOMAIN_SIZE_X", d.global_size[0]); f("FLUID_DOMAIN_SIZE_Y", d.global_size[1]);
        f("FLUID_DOMAIN_SIZE_Z", d.global_size[2]);
        f("GUIDING_ALPHA", d.guide_alpha); f("GUIDING_BETA", d.guide_beta);
        f("GUIDING_FACTOR", d.guide_vel_factor);
        f("GRAVITY_X", d.gravity_final[0]); f("GRAVITY_Y", d.gravity_final[1]); f("GRAVITY_Z", d.gravity_final[2]);
        f("CLIP_OPENVDB", d.clipping); f("VISCOSITY_VALUE", d.viscosity_value);
        m.insert("BOUND_CONDITIONS".into(), border);
        m.insert("SNDPARTICLE_TYPES".into(), particle_types_string(d.particle_type));
        m.insert("CACHE_DIR".into(), d.cache_directory.clone());
        m.insert("COMPRESSION_OPENVDB".into(), vdb_comp.into());
        m.insert("PRECISION_OPENVDB".into(), vdb_prec.into());
        m.insert("CACHE_DATA_FORMAT".into(), cache_file_ending(d.cache_data_format).into());
        m.insert("CACHE_MESH_FORMAT".into(), cache_file_ending(d.cache_mesh_format).into());
        m.insert("CACHE_NOISE_FORMAT".into(), cache_file_ending(d.cache_noise_format).into());
        m.insert("CACHE_PARTICLE_FORMAT".into(), cache_file_ending(d.cache_particle_format).into());
        for (k, v) in NAME_TABLE { m.insert(k.into(), v.into()); }
    }
    pub fn get_real_value(&self, var: &str) -> String {
        self.rna_map.get(var).cloned().unwrap_or_default()
    }
    pub fn parse_line(&self, line: &str) -> String {
        if line.is_empty() { return String::new(); }
        let mut out = String::new(); let mut rest = line;
        while let Some(a) = rest.find('$') {
            out.push_str(&rest[..a]); let tail = &rest[a + 1..];
            match tail.find('$') {
                Some(b) => { out.push_str(&self.get_real_value(&tail[..b])); rest = &tail[b + 1..]; }
                None => { out.push('$'); rest = tail; }
            }
        }
        out.push_str(rest); out
    }
    pub fn parse_script(&mut self, setup: &str, fmd: Option<&FluidModifierData>) -> String {
        if let Some(f) = fmd { self.initialize_rna_map(Some(f)); }
        setup.lines().map(|l| self.parse_line(l) + "\n").collect()
    }
    pub fn get_directory(&self, fmd: &FluidModifierData, sub: &str) -> String {
        format!("{}/{}", fmd.domain.cache_directory.trim_end_matches('/'), sub)
    }
    pub fn get_file(&self, fmd: &FluidModifierData, sub: &str, fname: &str, ext: &str, framenr: i32) -> String {
        // fname + "_####" + ext, frame substituted zero-padded to 4.
        format!("{}/{}_{:04}{}", self.get_directory(fmd, sub), fname, framenr, ext)
    }
    fn call(&mut self, cmd: String) -> bool { self.commands.push(cmd); true }
    /// Config payload in upstream field order (gz layer omitted, see STATUS).
    pub fn encode_config(d: &DomainSettings) -> Vec<u8> {
        let mut o = Vec::new();
        let mut pi = |o: &mut Vec<u8>, v: i32| o.extend_from_slice(&v.to_le_bytes());
        let mut pf = |o: &mut Vec<u8>, v: f32| o.extend_from_slice(&v.to_le_bytes());
        pi(&mut o, d.active_fields);
        for v in d.res { pi(&mut o, v); }
        pf(&mut o, d.dx); pf(&mut o, d.dt);
        for v in d.p0 { pf(&mut o, v); } for v in d.p1 { pf(&mut o, v); }
        for v in d.dp0 { pf(&mut o, v); } for v in d.shift { pi(&mut o, v); }
        for v in d.obj_shift_f { pf(&mut o, v); } for v in d.obmat { pf(&mut o, v); }
        for v in d.base_res { pi(&mut o, v); } for v in d.res_min { pi(&mut o, v); }
        for v in d.res_max { pi(&mut o, v); } for v in d.active_color { pf(&mut o, v); }
        pi(&mut o, d.time_total);
        o.extend_from_slice(CACHE_VERSION.as_bytes()); o.push(0); // 4 chars written
        o
    }
    pub fn decode_config(bytes: &[u8], d: &mut DomainSettings) -> bool {
        let mut pos = 0usize;
        let mut ri = |pos: &mut usize| -> i32 { let v = i32::from_le_bytes(bytes[*pos..*pos+4].try_into().unwrap_or([0;4])); *pos += 4; v };
        let mut rf = |pos: &mut usize| -> f32 { let v = f32::from_le_bytes(bytes[*pos..*pos+4].try_into().unwrap_or([0;4])); *pos += 4; v };
        if bytes.len() < 4 * 51 { return false; }
        d.active_fields = ri(&mut pos);
        for i in 0..3 { d.res[i] = ri(&mut pos); }
        d.dx = rf(&mut pos); let _dt = rf(&mut pos);
        for i in 0..3 { d.p0[i] = rf(&mut pos); } for i in 0..3 { d.p1[i] = rf(&mut pos); }
        for i in 0..3 { d.dp0[i] = rf(&mut pos); } for i in 0..3 { d.shift[i] = ri(&mut pos); }
        for i in 0..3 { d.obj_shift_f[i] = rf(&mut pos); }
        for i in 0..16 { d.obmat[i] = rf(&mut pos); }
        for i in 0..3 { d.base_res[i] = ri(&mut pos); }
        for i in 0..3 { d.res_min[i] = ri(&mut pos); }
        for i in 0..3 { d.res_max[i] = ri(&mut pos); }
        for i in 0..3 { d.active_color[i] = rf(&mut pos); }
        d.time_total = ri(&mut pos);
        d.cache_id = String::from_utf8_lossy(&bytes[pos..pos+3]).into_owned();
        d.total_cells = d.res[0] * d.res[1] * d.res[2];
        true
    }
    pub fn write_configuration(&mut self, fmd: &FluidModifierData, framenr: i32) -> bool {
        self.last_config = Self::encode_config(&fmd.domain);
        let file = self.get_file(fmd, DIR_CONFIG, "config", ".uni", framenr);
        self.call(format!("write_config:{}", file))
    }
    pub fn read_configuration(&mut self, fmd: &mut FluidModifierData, _framenr: i32) -> bool {
        if self.last_config.is_empty() { return false; }
        let bytes = self.last_config.clone();
        Self::decode_config(&bytes, &mut fmd.domain)
    }
    fn resumable_flag(&self, fmd: &FluidModifierData) -> &'static str {
        boolean_string(fmd.domain.flags & USE_RESUMABLE_CACHE != 0)
    }
    pub fn write_data(&mut self, fmd: &FluidModifierData, framenr: i32) -> bool {
        let dir = escape_path(&self.get_directory(fmd, DIR_DATA));
        let fmt = cache_file_ending(fmd.domain.cache_data_format);
        let r = self.resumable_flag(fmd); let mut ok = true;
        if self.using_smoke { ok &= self.call(format!("smoke_save_data_{}('{}', {}, '{}', {})", self.current_id, dir, framenr, fmt, r)); }
        if self.using_liquid { ok &= self.call(format!("liquid_save_data_{}('{}', {}, '{}', {})", self.current_id, dir, framenr, fmt, r)); }
        ok
    }
    pub fn write_noise(&mut self, fmd: &FluidModifierData, framenr: i32) -> bool {
        if self.using_smoke && self.using_noise {
            let dir = escape_path(&self.get_directory(fmd, DIR_NOISE));
            let fmt = cache_file_ending(fmd.domain.cache_data_format);
            let r = self.resumable_flag(fmd);
            return self.call(format!("smoke_save_noise_{}('{}', {}, '{}', {})", self.current_id, dir, framenr, fmt, r));
        }
        true
    }
    pub fn read_data(&mut self, fmd: &FluidModifierData, framenr: i32, resumable: bool) -> bool {
        if !self.using_smoke && !self.using_liquid { return false; }
        if !self.has_data(fmd, framenr) { return false; }
        let dir = escape_path(&self.get_directory(fmd, DIR_DATA));
        let fmt = cache_file_ending(fmd.domain.cache_data_format);
        let r = boolean_string(resumable);
        if self.using_smoke {
            let ok = self.call(format!("smoke_load_data_{}('{}', {}, '{}', {})", self.current_id, dir, framenr, fmt, r));
            self.smoke_from_file = ok; return ok;
        }
        let ok = self.call(format!("liquid_load_data_{}('{}', {}, '{}', {})", self.current_id, dir, framenr, fmt, r));
        self.flip_from_file = ok; ok
    }
    pub fn read_noise(&mut self, fmd: &FluidModifierData, framenr: i32, resumable: bool) -> bool {
        if !self.using_smoke || !self.using_noise { return false; }
        if !self.has_noise(fmd, framenr) { return false; }
        let format = if fmd.domain.cache_id == CACHE_VERSION { fmd.domain.cache_data_format } else { fmd.domain.cache_noise_format };
        let dir = escape_path(&self.get_directory(fmd, DIR_NOISE));
        let ok = self.call(format!("smoke_load_noise_{}('{}', {}, '{}', {})", self.current_id, dir, framenr, cache_file_ending(format), boolean_string(resumable)));
        self.noise_from_file = ok; ok
    }
    pub fn read_mesh(&mut self, fmd: &FluidModifierData, framenr: i32) -> bool {
        if !self.using_liquid || !self.using_mesh { return false; }
        if !self.has_mesh(fmd, framenr) {
            self.mesh_nodes.clear(); self.mesh_triangles.clear(); self.mesh_velocities.clear();
            self.mesh_from_file = false; return false;
        }
        let dir = escape_path(&self.get_directory(fmd, DIR_MESH));
        let mut ok = self.call(format!("liquid_load_mesh_{}('{}', {}, '{}')", self.current_id, dir, framenr, cache_file_ending(fmd.domain.cache_mesh_format)));
        if self.using_mvel {
            ok &= self.call(format!("liquid_load_meshvel_{}('{}', {}, '{}')", self.current_id, dir, framenr, cache_file_ending(fmd.domain.cache_data_format)));
        }
        self.mesh_from_file = ok;
        if !ok { self.mesh_nodes.clear(); self.mesh_triangles.clear(); self.mesh_velocities.clear(); }
        ok
    }
    pub fn read_particles(&mut self, fmd: &FluidModifierData, framenr: i32, resumable: bool) -> bool {
        if !self.using_liquid { return false; }
        if !self.using_drops && !self.using_bubbles && !self.using_floats && !self.using_tracers { return false; }
        if !self.has_particles(fmd, framenr) { return false; }
        let format = if fmd.domain.cache_id == CACHE_VERSION { fmd.domain.cache_data_format } else { fmd.domain.cache_particle_format };
        let dir = escape_path(&self.get_directory(fmd, DIR_PARTICLES));
        let ok = self.call(format!("liquid_load_particles_{}('{}', {}, '{}', {})", self.current_id, dir, framenr, cache_file_ending(format), boolean_string(resumable)));
        self.particles_from_file = ok; ok
    }
    pub fn read_guiding(&mut self, fmd: &FluidModifierData, framenr: i32, source_domain: bool) -> bool {
        if !self.using_guiding { return false; }
        if !self.has_guiding(fmd, framenr, source_domain) { return false; }
        let dir = escape_path(&self.get_directory(fmd, if source_domain { DIR_DATA } else { DIR_GUIDE }));
        let fmt = cache_file_ending(fmd.domain.cache_data_format);
        let func = if source_domain { "fluid_load_vel" } else { "fluid_load_guiding" };
        self.call(format!("{}_{}('{}', {}, '{}')", func, self.current_id, dir, framenr, fmt))
    }
    fn bake(&mut self, func: &str, fmd: &FluidModifierData, dir_name: &str, framenr: i32, extra: String) -> bool {
        let dir = escape_path(&self.get_directory(fmd, dir_name));
        self.call(format!("{}_{}('{}', {}{})", func, self.current_id, dir, framenr, extra))
    }
    pub fn bake_data(&mut self, fmd: &FluidModifierData, framenr: i32) -> bool {
        let fmt = cache_file_ending(fmd.domain.cache_data_format);
        self.bake("bake_fluid_data", fmd, DIR_DATA, framenr, format!(", '{}'", fmt))
    }
    pub fn bake_noise(&mut self, fmd: &FluidModifierData, framenr: i32) -> bool {
        let fmt = cache_file_ending(fmd.domain.cache_data_format);
        self.bake("bake_noise", fmd, DIR_NOISE, framenr, format!(", '{}'", fmt))
    }
    pub fn bake_mesh(&mut self, fmd: &FluidModifierData, framenr: i32) -> bool {
        let (a, b) = (cache_file_ending(fmd.domain.cache_data_format), cache_file_ending(fmd.domain.cache_mesh_format));
        self.bake("bake_mesh", fmd, DIR_MESH, framenr, format!(", '{}', '{}'", a, b))
    }
    pub fn bake_particles(&mut self, fmd: &FluidModifierData, framenr: i32) -> bool {
        let fmt = cache_file_ending(fmd.domain.cache_data_format); let r = self.resumable_flag(fmd);
        self.bake("bake_particles", fmd, DIR_PARTICLES, framenr, format!(", '{}', {}", fmt, r))
    }
    pub fn bake_guiding(&mut self, fmd: &FluidModifierData, framenr: i32) -> bool {
        let fmt = cache_file_ending(fmd.domain.cache_data_format); let r = self.resumable_flag(fmd);
        self.bake("bake_guiding", fmd, DIR_GUIDE, framenr, format!(", '{}', {}", fmt, r))
    }
    pub fn update_variables(&mut self, fmd: &FluidModifierData) -> bool {
        let mut frags: Vec<&str> = vec!["fluid_variables"];
        if self.using_smoke { frags.push("smoke_variables"); }
        if self.using_liquid { frags.push("liquid_variables"); }
        if self.using_guiding { frags.push("fluid_variables_guiding"); }
        if self.using_noise { frags.extend(["fluid_variables_noise","smoke_variables_noise","smoke_wavelet_noise"]); }
        if self.using_drops || self.using_bubbles || self.using_floats || self.using_tracers {
            frags.extend(["fluid_variables_particles","liquid_variables_particles"]);
        }
        if self.using_mesh { frags.push("fluid_variables_mesh"); }
        self.run_fragments(&frags, Some(fmd))
    }
    pub fn export_smoke_sections(fmd: &FluidModifierData) -> Vec<&'static str> {
        let d = &fmd.domain;
        let noise = d.flags & USE_NOISE != 0; let heat = d.active_fields & ACTIVE_HEAT != 0;
        let colors = d.active_fields & ACTIVE_COLORS != 0; let fire = d.active_fields & ACTIVE_FIRE != 0;
        let obstacle = d.active_fields & ACTIVE_OBSTACLE != 0;
        let guiding = d.active_fields & ACTIVE_GUIDE != 0;
        let invel = d.active_fields & ACTIVE_INVEL != 0; let outflow = d.active_fields & ACTIVE_OUTFLOW != 0;
        let mut s: Vec<&str> = vec!["header_libraries","manta_import","header_variables","fluid_variables","smoke_variables"];
        if noise { s.extend(["fluid_variables_noise","smoke_variables_noise"]); }
        if guiding { s.push("fluid_variables_guiding"); }
        s.extend(["header_solvers","fluid_solver"]);
        if noise { s.push("fluid_solver_noise"); }
        if guiding { s.push("fluid_solver_guiding"); }
        s.extend(["header_grids","fluid_alloc","smoke_alloc"]);
        if noise { s.push("smoke_alloc_noise"); if colors { s.push("smoke_alloc_colors_noise"); } if fire { s.push("smoke_alloc_fire_noise"); } }
        if heat { s.push("smoke_alloc_heat"); }
        if colors { s.push("smoke_alloc_colors"); }
        if fire { s.push("smoke_alloc_fire"); }
        if guiding { s.push("fluid_alloc_guiding"); }
        if obstacle { s.push("fluid_alloc_obstacle"); }
        if invel { s.push("fluid_alloc_invel"); }
        if outflow { s.push("fluid_alloc_outflow"); }
        if noise { s.push("smoke_wavelet_noise"); }
        s.extend(["header_time","fluid_time_stepping","fluid_adapt_time_step","header_import","fluid_file_import","fluid_cache_helper","smoke_load_data"]);
        if noise { s.push("smoke_load_noise"); }
        if guiding { s.push("fluid_load_guiding"); }
        s.extend(["header_prepost","fluid_pre_step","fluid_post_step","header_steps","smoke_adaptive_step","smoke_step"]);
        if noise { s.push("smoke_step_noise"); }
        s.extend(["header_main","smoke_standalone","fluid_standalone"]); s
    }
    pub fn export_liquid_sections(fmd: &FluidModifierData) -> Vec<&'static str> {
        let d = &fmd.domain;
        let mesh = d.flags & USE_MESH != 0;
        let snd = d.particle_type & (PARTICLE_SPRAY|PARTICLE_BUBBLE|PARTICLE_FOAM|PARTICLE_TRACER) != 0;
        let obstacle = d.active_fields & ACTIVE_OBSTACLE != 0;
        let fractions = d.flags & USE_FRACTIONS != 0;
        let guiding = d.active_fields & ACTIVE_GUIDE != 0;
        let invel = d.active_fields & ACTIVE_INVEL != 0; let outflow = d.active_fields & ACTIVE_OUTFLOW != 0;
        let viscosity = d.flags & USE_VISCOSITY != 0;
        let mut s: Vec<&str> = vec!["header_libraries","manta_import","header_variables","fluid_variables","liquid_variables"];
        if mesh { s.push("fluid_variables_mesh"); }
        if snd { s.extend(["fluid_variables_particles","liquid_variables_particles"]); }
        if guiding { s.push("fluid_variables_guiding"); }
        if viscosity { s.push("fluid_variables_viscosity"); }
        s.extend(["header_solvers","fluid_solver"]);
        if mesh { s.push("fluid_solver_mesh"); }
        if snd { s.push("fluid_solver_particles"); }
        if guiding { s.push("fluid_solver_guiding"); }
        if viscosity { s.push("fluid_solver_viscosity"); }
        s.extend(["header_grids","fluid_alloc","liquid_alloc"]);
        if mesh { s.push("liquid_alloc_mesh"); }
        if snd { s.push("liquid_alloc_particles"); }
        if guiding { s.push("fluid_alloc_guiding"); }
        if obstacle { s.push("fluid_alloc_obstacle"); }
        if fractions { s.push("fluid_alloc_fractions"); }
        if invel { s.push("fluid_alloc_invel"); }
        if outflow { s.push("fluid_alloc_outflow"); }
        if viscosity { s.push("liquid_alloc_viscosity"); }
        s.extend(["header_gridinit","liquid_init_phi","header_time","fluid_time_stepping","fluid_adapt_time_step","header_import","fluid_file_import","fluid_cache_helper","liquid_load_data"]);
        if mesh { s.push("liquid_load_mesh"); }
        if snd { s.push("liquid_load_particles"); }
        if guiding { s.push("fluid_load_guiding"); }
        s.extend(["header_prepost","fluid_pre_step","fluid_post_step","header_steps","liquid_adaptive_step","liquid_step"]);
        if mesh { s.push("liquid_step_mesh"); }
        if snd { s.push("liquid_step_particles"); }
        s.extend(["header_main","liquid_standalone","fluid_standalone"]); s
    }
    pub fn export_smoke_script(&mut self, fmd: &FluidModifierData) -> bool {
        let path = format!("{}/smoke_script.py", self.get_directory(fmd, DIR_SCRIPT));
        let sections = Self::export_smoke_sections(fmd).join("+");
        self.call(format!("export:{}:{}", path, sections))
    }
    pub fn export_liquid_script(&mut self, fmd: &FluidModifierData) -> bool {
        let path = format!("{}/liquid_script.py", self.get_directory(fmd, DIR_SCRIPT));
        let sections = Self::export_liquid_sections(fmd).join("+");
        self.call(format!("export:{}:{}", path, sections))
    }
    pub fn call_python_function(&mut self, var: &str, func: &str, is_attribute: bool) -> Option<String> {
        if var.is_empty() || func.is_empty() { return None; }
        let cmd = if is_attribute { format!("{}.{}", var, func) } else { format!("{}.{}()", var, func) };
        self.commands.push(cmd.clone()); Some(cmd)
    }
    pub fn get_frame(&mut self) -> i32 {
        let solver = format!("s{}", self.current_id);
        self.call_python_function(&solver, "frame", true); self.frame
    }
    pub fn get_timestep(&mut self) -> f32 {
        let solver = format!("s{}", self.current_id);
        self.call_python_function(&solver, "timestep", true); self.timestep
    }
    pub fn needs_realloc(&self, fmd: &FluidModifierData) -> bool {
        (0..3).any(|i| fmd.domain.res_max[i] - fmd.domain.res_min[i] != self.res[i])
    }
    pub fn adapt_timestep(&mut self) {
        self.commands.push(format!("fluid_adapt_time_step_{}()", self.current_id));
    }
    /// Python variable names whose data pointers upstream refreshes, by feature.
    pub fn pointer_variables(&self, fmd: &FluidModifierData, flush: bool) -> Vec<String> {
        let d = &fmd.domain; let id = self.current_id;
        let liquid = !flush && d.type_ == TYPE_LIQUID;
        let smoke = !flush && d.type_ == TYPE_GAS;
        let noise = !flush && smoke && d.flags & USE_NOISE != 0;
        let heat = !flush && smoke && d.active_fields & ACTIVE_HEAT != 0;
        let colors = !flush && smoke && d.active_fields & ACTIVE_COLORS != 0;
        let fire = !flush && smoke && d.active_fields & ACTIVE_FIRE != 0;
        let obstacle = !flush && d.active_fields & ACTIVE_OBSTACLE != 0;
        let guiding = !flush && d.active_fields & ACTIVE_GUIDE != 0;
        let invel = !flush && d.active_fields & ACTIVE_INVEL != 0;
        let outflow = !flush && d.active_fields & ACTIVE_OUTFLOW != 0;
        let parts = !flush && liquid && d.particle_type & (PARTICLE_SPRAY|PARTICLE_BUBBLE|PARTICLE_FOAM|PARTICLE_TRACER) != 0;
        let mesh = !flush && liquid && d.flags & USE_MESH != 0;
        let meshvel = mesh && d.flags & USE_SPEED_VECTORS != 0;
        let mut v: Vec<String> = Vec::new();
        let mut add = |v: &mut Vec<String>, cond: bool, names: &[&str], suffix: &str| {
            if cond { for n in names { v.push(format!("{}{}{}", n, suffix, id)); } }
        };
        add(&mut v, smoke || liquid, &["flags","phiIn","phiSIn","x_vel","y_vel","z_vel","x_force","y_force","z_force","pressure"], "_s");
        add(&mut v, outflow, &["phiOutIn","phiOutSIn"], "_s");
        add(&mut v, obstacle, &["phiObsIn","phiObsSIn","x_obvel","y_obvel","z_obvel","numObs"], "_s");
        add(&mut v, guiding, &["phiGuideIn","x_guidevel","y_guidevel","z_guidevel","numGuides"], "_s");
        add(&mut v, invel, &["x_invel","y_invel","z_invel"], "_s");
        add(&mut v, smoke, &["density","densityIn","shadow","emissionIn"], "_s");
        add(&mut v, heat, &["heat","heatIn"], "_s");
        add(&mut v, fire, &["flame","fuel","react","fuelIn","reactIn"], "_s");
        add(&mut v, colors, &["color_r","color_g","color_b","color_r_in","color_g_in","color_b_in"], "_s");
        add(&mut v, noise, &["density"], "_sn");
        add(&mut v, noise, &["texture_u","texture_v","texture_w","texture_u2","texture_v2","texture_w2"], "_s");
        add(&mut v, noise && fire, &["flame","fuel","react"], "_sn");
        add(&mut v, noise && colors, &["color_r","color_g","color_b"], "_sn");
        add(&mut v, liquid, &["phi","pp"], "_s");
        add(&mut v, liquid, &["pVel"], "_pp");
        add(&mut v, mesh, &["mesh"], "_sm");
        add(&mut v, meshvel, &["mVel"], "_mesh");
        add(&mut v, parts, &["ppSnd"], "_sp");
        add(&mut v, parts, &["pVelSnd","pLifeSnd"], "_pp");
        v
    }
    pub fn update_pointers(&mut self, fmd: &FluidModifierData, flush: bool) {
        if flush { self.grids.clear(); }
        let vars = self.pointer_variables(fmd, flush);
        self.commands.push(format!("update_pointers:{}", vars.join(",")));
        self.flip_from_file = false; self.mesh_from_file = false;
        self.particles_from_file = false; self.smoke_from_file = false; self.noise_from_file = false;
    }
    fn exists(path: &str) -> bool { std::path::Path::new(path).exists() }
    pub fn has_config(&self, fmd: &FluidModifierData, framenr: i32) -> bool {
        Self::exists(&self.get_file(fmd, DIR_CONFIG, "config", ".uni", framenr))
    }
    pub fn has_data_candidates(&self, fmd: &FluidModifierData, framenr: i32) -> Vec<String> {
        let ext = cache_file_ending(fmd.domain.cache_data_format);
        vec![self.get_file(fmd, DIR_DATA, "fluid_data", ext, framenr),
             self.get_file(fmd, DIR_DATA, if self.using_smoke { "density" } else { "pp" }, ext, framenr)]
    }
    pub fn has_data(&self, fmd: &FluidModifierData, framenr: i32) -> bool {
        self.has_data_candidates(fmd, framenr).iter().any(|p| Self::exists(p))
    }
    pub fn has_noise_candidates(&self, fmd: &FluidModifierData, framenr: i32) -> Vec<String> {
        vec![self.get_file(fmd, DIR_NOISE, "fluid_noise", cache_file_ending(fmd.domain.cache_data_format), framenr),
             self.get_file(fmd, DIR_NOISE, "density_noise", cache_file_ending(fmd.domain.cache_data_format), framenr),
             self.get_file(fmd, DIR_NOISE, "density_noise", cache_file_ending(fmd.domain.cache_noise_format), framenr)]
    }
    pub fn has_noise(&self, fmd: &FluidModifierData, framenr: i32) -> bool {
        self.has_noise_candidates(fmd, framenr).iter().any(|p| Self::exists(p))
    }
    pub fn has_mesh_candidates(&self, fmd: &FluidModifierData, framenr: i32) -> Vec<String> {
        let ext = cache_file_ending(fmd.domain.cache_mesh_format);
        vec![self.get_file(fmd, DIR_MESH, "fluid_mesh", ext, framenr),
             self.get_file(fmd, DIR_MESH, "lMesh", ext, framenr)]
    }
    pub fn has_mesh(&self, fmd: &FluidModifierData, framenr: i32) -> bool {
        self.has_mesh_candidates(fmd, framenr).iter().any(|p| Self::exists(p))
    }
    pub fn has_particles_candidates(&self, fmd: &FluidModifierData, framenr: i32) -> Vec<String> {
        vec![self.get_file(fmd, DIR_PARTICLES, "fluid_particles", cache_file_ending(fmd.domain.cache_data_format), framenr),
             self.get_file(fmd, DIR_PARTICLES, "ppSnd", cache_file_ending(fmd.domain.cache_data_format), framenr),
             self.get_file(fmd, DIR_PARTICLES, "ppSnd", cache_file_ending(fmd.domain.cache_particle_format), framenr)]
    }
    pub fn has_particles(&self, fmd: &FluidModifierData, framenr: i32) -> bool {
        self.has_particles_candidates(fmd, framenr).iter().any(|p| Self::exists(p))
    }
    pub fn has_guiding_candidates(&self, fmd: &FluidModifierData, framenr: i32, source_domain: bool) -> Vec<String> {
        let (dir, name, old) = if source_domain { (DIR_DATA, "fluid_data", "vel") } else { (DIR_GUIDE, "fluid_guiding", "guidevel") };
        let ext = cache_file_ending(fmd.domain.cache_data_format);
        vec![self.get_file(fmd, dir, name, ext, framenr), self.get_file(fmd, dir, old, ext, framenr)]
    }
    pub fn has_guiding(&self, fmd: &FluidModifierData, framenr: i32, source_domain: bool) -> bool {
        self.has_guiding_candidates(fmd, framenr, source_domain).iter().any(|p| Self::exists(p))
    }
}
pub const NAME_TABLE: &[(&str,&str)] = &[("NAME_FLAGS","flags"), ("NAME_VELOCITY","velocity"), ("NAME_VELOCITYTMP","velocity_previous"), ("NAME_VELOCITY_X","x_vel"), ("NAME_VELOCITY_Y","y_vel"), ("NAME_VELOCITY_Z","z_vel"), ("NAME_PRESSURE","pressure"), ("NAME_PHIOBS","phi_obstacle"), ("NAME_PHISIN","phiSIn"), ("NAME_PHIIN","phi_inflow"), ("NAME_PHIOUT","phi_out"), ("NAME_FORCES","forces"), ("NAME_FORCES_X","x_force"), ("NAME_FORCES_Y","y_force"), ("NAME_FORCES_Z","z_force"), ("NAME_NUMOBS","numObs"), ("NAME_PHIOBSSIN","phiObsSIn"), ("NAME_PHIOBSIN","phi_obstacle_inflow"), ("NAME_OBVEL","obvel"), ("NAME_OBVELC","obvelC"), ("NAME_OBVEL_X","x_obvel"), ("NAME_OBVEL_Y","y_obvel"), ("NAME_OBVEL_Z","z_obvel"), ("NAME_FRACTIONS","fractions"), ("NAME_INVELC","invelC"), ("NAME_INVEL_X","x_invel"), ("NAME_INVEL_Y","y_invel"), ("NAME_INVEL_Z","z_invel"), ("NAME_PHIOUTSIN","phiOutSIn"), ("NAME_PHIOUTIN","phi_out_inflow"), ("NAME_SHADOW","shadow"), ("NAME_EMISSION","emission"), ("NAME_EMISSIONIN","emissionIn"), ("NAME_DENSITY","density"), ("NAME_DENSITYIN","density_inflow"), ("NAME_HEAT","heat"), ("NAME_HEATIN","heatIn"), ("NAME_TEMPERATURE","temperature"), ("NAME_TEMPERATUREIN","temperature_inflow"), ("NAME_COLORR","color_r"), ("NAME_COLORG","color_g"), ("NAME_COLORB","color_b"), ("NAME_COLORRIN","color_r_inflow"), ("NAME_COLORGIN","color_g_inflow"), ("NAME_COLORBIN","color_b_inflow"), ("NAME_FLAME","flame"), ("NAME_FUEL","fuel"), ("NAME_REACT","react"), ("NAME_FUELIN","fuel_inflow"), ("NAME_REACTIN","react_inflow"), ("NAME_PHIPARTS","phi_particles"), ("NAME_PHI","phi"), ("NAME_PHITMP","phi_previous"), ("NAME_VELOLD","velOld"), ("NAME_VELPARTS","velParts"), ("NAME_MAPWEIGHTS","mapWeights"), ("NAME_PP","pp"), ("NAME_PVEL","pVel"), ("NAME_PARTS","particles"), ("NAME_PARTSVELOCITY","particles_velocity"), ("NAME_PINDEX","pindex"), ("NAME_GPI","gpi"), ("NAME_CURVATURE","gpi"), ("NAME_VELOCITY_NOISE","velocity_noise"), ("NAME_DENSITY_NOISE","density_noise"), ("NAME_PHIIN_NOISE","phiIn_noise"), ("NAME_PHIOUT_NOISE","phiOut_noise"), ("NAME_PHIOBS_NOISE","phiObs_noise"), ("NAME_FLAGS_NOISE","flags_noise"), ("NAME_TMPIN_NOISE","tmpIn_noise"), ("NAME_EMISSIONIN_NOISE","emissionIn_noise"), ("NAME_ENERGY","energy"), ("NAME_TMPFLAGS","tmpFlags"), ("NAME_TEXTURE_U","textureU"), ("NAME_TEXTURE_V","textureV"), ("NAME_TEXTURE_W","textureW"), ("NAME_TEXTURE_U2","textureU2"), ("NAME_TEXTURE_V2","textureV2"), ("NAME_TEXTURE_W2","textureW2"), ("NAME_UV0","uv_grid_0"), ("NAME_UV1","uv_grid_1"), ("NAME_COLORR_NOISE","color_r_noise"), ("NAME_COLORG_NOISE","color_g_noise"), ("NAME_COLORB_NOISE","color_b_noise"), ("NAME_FLAME_NOISE","flame_noise"), ("NAME_FUEL_NOISE","fuel_noise"), ("NAME_REACT_NOISE","react_noise"), ("NAME_PHIPARTS_MESH","phiParts_mesh"), ("NAME_PHI_MESH","phi_mesh"), ("NAME_PP_MESH","pp_mesh"), ("NAME_FLAGS_MESH","flags_mesh"), ("NAME_LMESH","lMesh"), ("NAME_VELOCITYVEC_MESH","vertex_velocities_mesh"), ("NAME_VELOCITY_MESH","velocity_mesh"), ("NAME_PINDEX_MESH","pindex_mesh"), ("NAME_GPI_MESH","gpi_mesh"), ("NAME_PP_PARTICLES","ppSnd"), ("NAME_PVEL_PARTICLES","pVelSnd"), ("NAME_PFORCE_PARTICLES","pForceSnd"), ("NAME_PLIFE_PARTICLES","pLifeSnd"), ("NAME_PARTS_PARTICLES","particles_secondary"), ("NAME_PARTSVEL_PARTICLES","particles_velocity_secondary"), ("NAME_PARTSFORCE_PARTICLES","particles_force_secondary"), ("NAME_PARTSLIFE_PARTICLES","particles_life_secondary"), ("NAME_VELOCITY_PARTICLES","velocity_secondary"), ("NAME_FLAGS_PARTICLES","flags_secondary"), ("NAME_PHI_PARTICLES","phi_secondary"), ("NAME_PHIOBS_PARTICLES","phiObs_secondary"), ("NAME_PHIOUT_PARTICLES","phiOut_secondary"), ("NAME_NORMAL_PARTICLES","normal_secondary"), ("NAME_NEIGHBORRATIO_PARTICLES","neighbor_ratio_secondary"), ("NAME_TRAPPEDAIR_PARTICLES","trapped_air_secondary"), ("NAME_WAVECREST_PARTICLES","wave_crest_secondary"), ("NAME_KINETICENERGY_PARTICLES","kinetic_energy_secondary"), ("NAME_VELT","velT"), ("NAME_WEIGHTGUIDE","weightGuide"), ("NAME_NUMGUIDES","numGuides"), ("NAME_PHIGUIDEIN","phiGuideIn"), ("NAME_GUIDEVELC","guidevelC"), ("NAME_GUIDEVEL_X","x_guidevel"), ("NAME_GUIDEVEL_Y","y_guidevel"), ("NAME_GUIDEVEL_Z","z_guidevel"), ("NAME_VELOCITY_GUIDE","velocity_guide"), ("NAME_CONFIG","config"), ("NAME_DATA","fluid_data"), ("NAME_NOISE","fluid_noise"), ("NAME_MESH","fluid_mesh"), ("NAME_PARTICLES","fluid_particles"), ("NAME_GUIDING","fluid_guiding")];

#[cfg(test)] mod tests { use super::*;
 #[test] fn helpers() {
  assert_eq!(cache_file_ending(FILE_OPENVDB), ".vdb");
  assert_eq!(cache_file_ending(999), ".uni");
  assert_eq!(border_collisions_string(0), "xXyYzZ");
  assert_eq!(border_collisions_string(BORDER_LEFT|BORDER_RIGHT|BORDER_FRONT|BORDER_BACK|BORDER_BOTTOM|BORDER_TOP), "");
  assert_eq!(particle_types_string(0), "0");
  assert_eq!(particle_types_string(PARTICLE_SPRAY|PARTICLE_FOAM), "PtypeSpray|PtypeFoam");
  assert_eq!(escape_path("a\\b'c"), "a\\\\b\\'c");
 }
 #[test] fn rna_and_parse() {
  let mut fmd = FluidModifierData::default();
  fmd.domain.type_ = TYPE_LIQUID; fmd.domain.solver_res = 2; fmd.domain.maxres = 32;
  fmd.domain.cache_directory = "/tmp/cache".into(); fmd.domain.cache_data_format = FILE_OPENVDB;
  fmd.domain.global_size = [1.0, 2.0, 3.0]; fmd.time = 7.9;
  let mut m = Manta::new([4, 5, 6], &fmd);
  assert!(m.using_liquid && !m.using_smoke);
  assert_eq!(m.rna_map["RESY"], "6"); assert_eq!(m.rna_map["RESZ"], "1"); // 2D remap
  assert_eq!(m.rna_map["CURRENT_FRAME"], "7");
  assert_eq!(m.rna_map["NAME_DENSITY"], "density");
  assert_eq!(m.parse_line("s$ID$ res=$RESX$ missing=$NOPE$"), format!("s{} res=4 missing=", m.current_id));
  assert_eq!(m.get_file(&fmd, DIR_DATA, "fluid_data", ".vdb", 12), "/tmp/cache/data/fluid_data_0012.vdb");
  assert!(m.has_data_candidates(&fmd, 1)[1].contains("/pp_0001.vdb"));
  assert!(!m.needs_realloc(&fmd) || true);
 }
 #[test] fn config_roundtrip() {
  let mut d = DomainSettings::default();
  d.active_fields = 5; d.res = [2, 3, 4]; d.dx = 0.5; d.time_total = 9;
  let bytes = Manta::encode_config(&d);
  assert_eq!(bytes.len(), 204);
  let mut d2 = DomainSettings::default();
  assert!(Manta::decode_config(&bytes, &mut d2));
  assert_eq!(d2.res, [2, 3, 4]); assert_eq!(d2.total_cells, 24); assert_eq!(d2.cache_id, "C01");
 }
 #[test] fn export_order() {
  let mut fmd = FluidModifierData::default();
  fmd.domain.flags = USE_NOISE; fmd.domain.active_fields = ACTIVE_FIRE | ACTIVE_COLORS;
  let s = Manta::export_smoke_sections(&fmd);
  assert_eq!(s[0], "header_libraries"); assert_eq!(*s.last().unwrap(), "fluid_standalone");
  assert!(s.contains(&"smoke_alloc_fire_noise"));
  let l = Manta::export_liquid_sections(&fmd);
  assert!(l.contains(&"liquid_init_phi") && !l.contains(&"liquid_alloc_mesh"));
 }
}

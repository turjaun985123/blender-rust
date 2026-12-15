//! Rust port of upstream Blender file `source/blender/blenkernel/intern/fluid.cc` (commit 7d892b4e).
//! Self-contained subset: domain/flow/effector settings, grid field storage,
//! bounding-box maps, field application, cache/setter logic and sampling.
//! Omissions (all Mantaflow/Depsgraph/BVH-bound): the solver step and
//! guiding, obstacle/flow/effector emission from meshes and particles,
//! adaptive-domain adjustment, liquid/smoke geometry creation, modifier
//! process orchestration, and on-disk cache deletion (the flag updates and
//! directory list are returned instead). Without `WITH_FLUID` upstream only
//! the setter/sanitize/modifier-data API exists; that part is complete here.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/fluid.cc";
pub const ORIGINAL_LINES: u32 = 5072;
pub const STATUS: &str = "written-partial";
pub const DT_DEFAULT: f32 = 0.1;
pub const PHI_MAX: f32 = 9999.0;
pub const MOD_FLUID_TYPE_DOMAIN: i32 = 1 << 0;
pub const MOD_FLUID_TYPE_FLOW: i32 = 1 << 1;
pub const MOD_FLUID_TYPE_EFFEC: i32 = 1 << 2;
pub const FLUID_DOMAIN_USE_NOISE: i32 = 1 << 1;
pub const FLUID_DOMAIN_USE_ADAPTIVE_DOMAIN: i32 = 1 << 7;
pub const FLUID_DOMAIN_BORDER_FRONT: i32 = 1 << 1;
pub const FLUID_DOMAIN_BORDER_BACK: i32 = 1 << 2;
pub const FLUID_DOMAIN_BORDER_RIGHT: i32 = 1 << 3;
pub const FLUID_DOMAIN_BORDER_LEFT: i32 = 1 << 4;
pub const FLUID_DOMAIN_BORDER_TOP: i32 = 1 << 5;
pub const FLUID_DOMAIN_BORDER_BOTTOM: i32 = 1 << 6;
pub const FLUID_DOMAIN_TYPE_GAS: i32 = 0;
pub const FLUID_DOMAIN_TYPE_LIQUID: i32 = 1;
pub const FLUID_DOMAIN_ACTIVE_HEAT: i32 = 1 << 0;
pub const FLUID_DOMAIN_ACTIVE_FIRE: i32 = 1 << 1;
pub const FLUID_DOMAIN_ACTIVE_COLORS: i32 = 1 << 2;
pub const FLUID_DOMAIN_BAKING_DATA: i32 = 1 << 0;
pub const FLUID_DOMAIN_BAKED_DATA: i32 = 1 << 1;
pub const FLUID_DOMAIN_BAKING_NOISE: i32 = 1 << 2;
pub const FLUID_DOMAIN_BAKED_NOISE: i32 = 1 << 3;
pub const FLUID_DOMAIN_FIELD_DENSITY: i8 = 0;
pub const FLUID_DOMAIN_FIELD_HEAT: i8 = 1;
pub const FLUID_DOMAIN_FIELD_FUEL: i8 = 2;
pub const FLUID_DOMAIN_FIELD_REACT: i8 = 3;
pub const FLUID_DOMAIN_FIELD_FLAME: i8 = 4;
pub const FLUID_DOMAIN_FIELD_COLOR_R: i8 = 8;
pub const FLUID_DOMAIN_FIELD_COLOR_G: i8 = 9;
pub const FLUID_DOMAIN_FIELD_COLOR_B: i8 = 10;
pub const FLUID_DOMAIN_FIELD_PHI: i8 = 14;
pub const FLUID_DOMAIN_FIELD_PHI_IN: i8 = 15;
pub const FLUID_DOMAIN_FIELD_PHI_OUT: i8 = 16;
pub const FLUID_DOMAIN_FIELD_PHI_OBSTACLE: i8 = 17;
pub const FLUID_FLOW_TYPE_SMOKE: i32 = 1;
pub const FLUID_FLOW_TYPE_FIRE: i32 = 2;
pub const FLUID_FLOW_TYPE_SMOKEFIRE: i32 = 3;
pub const FLUID_FLOW_TYPE_LIQUID: i32 = 4;
pub const FLUID_FLOW_BEHAVIOR_INFLOW: i32 = 0;
pub const FLUID_FLOW_BEHAVIOR_OUTFLOW: i32 = 1;
pub const FLUID_FLOW_BEHAVIOR_GEOMETRY: i32 = 2;
pub const FLUID_FLOW_ABSOLUTE: i32 = 1 << 1;
pub const FLUID_FLOW_NEEDS_UPDATE: i32 = 1 << 7;
pub const FLUID_EFFECTOR_NEEDS_UPDATE: i32 = 1 << 3;
pub const VDB_PRECISION_MINI_FLOAT: i8 = 2;
pub const VDB_PRECISION_HALF_FLOAT: i8 = 0;
pub const OB_WIRE: i16 = 2;
pub const OB_SOLID: i16 = 3;
/// Cache sub-directory names under the domain cache directory.
pub const FLUID_DOMAIN_DIR_CONFIG: &str = "config";
pub const FLUID_DOMAIN_DIR_DATA: &str = "data";
pub const FLUID_DOMAIN_DIR_SCRIPT: &str = "script";
pub const FLUID_DOMAIN_DIR_NOISE: &str = "noise";
pub const FLUID_DOMAIN_DIR_MESH: &str = "mesh";
pub const FLUID_DOMAIN_DIR_PARTICLES: &str = "particles";
pub const FLUID_DOMAIN_DIR_GUIDE: &str = "guide";
pub const FLUID_DOMAIN_DIR_DEFAULT: &str = "cache_fluid";
// Cache flags (kept in one place to avoid the arithmetic above).
pub mod cache_flag {
    pub const BAKING_DATA: i32 = 1 << 0;
    pub const BAKED_DATA: i32 = 1 << 1;
    pub const BAKING_NOISE: i32 = 1 << 2;
    pub const BAKED_NOISE: i32 = 1 << 3;
    pub const BAKING_MESH: i32 = 1 << 4;
    pub const BAKED_MESH: i32 = 1 << 5;
    pub const BAKING_PARTICLES: i32 = 1 << 6;
    pub const BAKED_PARTICLES: i32 = 1 << 7;
    pub const BAKING_GUIDE: i32 = 1 << 8;
    pub const BAKED_GUIDE: i32 = 1 << 9;
    pub const OUTDATED_DATA: i32 = 1 << 10;
    pub const OUTDATED_NOISE: i32 = 1 << 11;
    pub const OUTDATED_MESH: i32 = 1 << 12;
    pub const OUTDATED_PARTICLES: i32 = 1 << 13;
    pub const OUTDATED_GUIDE: i32 = 1 << 14;
}
pub use cache_flag::{
    OUTDATED_DATA as FLUID_DOMAIN_OUTDATED_DATA,
    OUTDATED_NOISE as FLUID_DOMAIN_OUTDATED_NOISE,
    OUTDATED_MESH as FLUID_DOMAIN_OUTDATED_MESH,
    OUTDATED_PARTICLES as FLUID_DOMAIN_OUTDATED_PARTICLES,
    OUTDATED_GUIDE as FLUID_DOMAIN_OUTDATED_GUIDE,
};

/// Grid field storage replacing the Mantaflow object. Optional fields are
/// present only when the corresponding feature is active.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FluidGrid {
    pub res: [i32; 3],
    pub density: Vec<f32>, pub react: Vec<f32>, pub flame: Vec<f32>,
    pub fuel: Vec<f32>, pub heat: Vec<f32>,
    pub vel_x: Vec<f32>, pub vel_y: Vec<f32>, pub vel_z: Vec<f32>,
    pub color_r: Vec<f32>, pub color_g: Vec<f32>, pub color_b: Vec<f32>,
    pub shadow: Vec<f32>,
    pub has_heat: bool, pub has_fuel: bool, pub has_colors: bool,
    // Noise (wavelet) fields at `res * noise_scale`.
    pub noise_res: [i32; 3],
    pub noise_density: Vec<f32>, pub noise_flame: Vec<f32>,
    pub noise_fuel: Vec<f32>, pub noise_react: Vec<f32>,
    pub noise_color_r: Vec<f32>, pub noise_color_g: Vec<f32>,
    pub noise_color_b: Vec<f32>,
    pub texture_u: Vec<f32>, pub texture_v: Vec<f32>, pub texture_w: Vec<f32>,
    pub texture_u2: Vec<f32>, pub texture_v2: Vec<f32>, pub texture_w2: Vec<f32>,
}
impl FluidGrid {
    pub fn new(res: [i32; 3], noise_scale: i32) -> Self {
        let cells = (res[0] * res[1] * res[2]).max(0) as usize;
        let noise_res = [res[0] * noise_scale, res[1] * noise_scale,
                         res[2] * noise_scale];
        let noise_cells = (noise_res[0] * noise_res[1] * noise_res[2]).max(0) as usize;
        let field = |n: usize| vec![0.0; n];
        Self { res, density: field(cells), react: field(cells),
            flame: field(cells), fuel: field(cells), heat: field(cells),
            vel_x: field(cells), vel_y: field(cells), vel_z: field(cells),
            color_r: field(cells), color_g: field(cells), color_b: field(cells),
            shadow: field(cells), has_heat: false, has_fuel: false,
            has_colors: false, noise_res,
            noise_density: field(noise_cells), noise_flame: field(noise_cells),
            noise_fuel: field(noise_cells), noise_react: field(noise_cells),
            noise_color_r: field(noise_cells), noise_color_g: field(noise_cells),
            noise_color_b: field(noise_cells),
            texture_u: field(cells), texture_v: field(cells),
            texture_w: field(cells), texture_u2: field(cells),
            texture_v2: field(cells), texture_w2: field(cells) }
    }
    pub fn total_cells(&self) -> usize { self.density.len() }
}
/// Flat grid index, x fastest (Mantaflow layout).
pub fn manta_get_index(x: i32, res_x: i32, y: i32, res_y: i32, z: i32) -> usize {
    (x + res_x * (y + res_y * z)) as usize
}

#[derive(Clone, Debug, PartialEq)]
pub struct FluidDomainSettings {
    pub fluid: Option<FluidGrid>,
    pub flags: i32, pub ty: i32, pub border_collisions: i32,
    pub particle_type: i32, pub active_fields: i32,
    pub maxres: i32, pub noise_scale: i32, pub adapt_res: i32,
    pub boundary_width: i32,
    pub res: [i32; 3], pub base_res: [i32; 3], pub res_noise: [i32; 3],
    pub res_min: [i32; 3], pub res_max: [i32; 3], pub total_cells: i32,
    pub shift: [i32; 3], pub shift_f: [f32; 3], pub prev_loc: [f32; 3],
    pub p0: [f32; 3], pub p1: [f32; 3], pub dp0: [f32; 3],
    pub cell_size: [f32; 3], pub global_size: [f32; 3],
    pub dx: f32, pub scale: f32,
    pub imat: [[f32; 4]; 4], pub obmat: [[f32; 4]; 4],
    pub gravity: [f32; 3], pub gravity_final: [f32; 3],
    pub global_gravity_weight: f32,
    pub time_scale: f32, pub frame_length: f32, pub dt: f32,
    pub time_per_frame: f32,
    pub cache_directory: String, pub cache_flag: i32,
    pub cache_frame_start: i32, pub cache_frame_end: i32,
    pub cache_frame_pause_data: i32, pub cache_frame_pause_noise: i32,
    pub cache_frame_pause_mesh: i32, pub cache_frame_pause_particles: i32,
    pub cache_frame_pause_guide: i32,
    pub cache_mesh_format: i32, pub cache_data_format: i32,
    pub cache_particle_format: i32, pub cache_noise_format: i32,
    pub coba_field: i8, pub openvdb_data_depth: i8,
    pub has_coba: bool, pub shared_caches: bool,
}
impl Default for FluidDomainSettings {
    fn default() -> Self { Self {
        fluid: None, flags: 0, ty: FLUID_DOMAIN_TYPE_GAS,
        border_collisions: 0, particle_type: 0, active_fields: 0,
        maxres: 64, noise_scale: 2, adapt_res: 0, boundary_width: 1,
        res: [0; 3], base_res: [0; 3], res_noise: [0; 3],
        res_min: [0; 3], res_max: [0; 3], total_cells: 0,
        shift: [0; 3], shift_f: [0.0; 3], prev_loc: [0.0; 3],
        p0: [0.0; 3], p1: [0.0; 3], dp0: [0.0; 3],
        cell_size: [0.0; 3], global_size: [0.0; 3], dx: 0.0, scale: 1.0,
        imat: identity4(), obmat: identity4(),
        gravity: [0.0, 0.0, -9.81], gravity_final: [0.0; 3],
        global_gravity_weight: 1.0, time_scale: 1.0, frame_length: 0.0,
        dt: 0.0, time_per_frame: 0.0,
        cache_directory: String::new(), cache_flag: 0,
        cache_frame_start: 1, cache_frame_end: 250,
        cache_frame_pause_data: 0, cache_frame_pause_noise: 0,
        cache_frame_pause_mesh: 0, cache_frame_pause_particles: 0,
        cache_frame_pause_guide: 0,
        cache_mesh_format: 0, cache_data_format: 0,
        cache_particle_format: 0, cache_noise_format: 0,
        coba_field: FLUID_DOMAIN_FIELD_DENSITY,
        openvdb_data_depth: VDB_PRECISION_HALF_FLOAT,
        has_coba: false, shared_caches: false } }
}
pub fn identity4() -> [[f32; 4]; 4] {
    [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0],
     [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]]
}
fn mul_m4_v3(m: &[[f32; 4]; 4], v: [f32; 3]) -> [f32; 3] {
    // Column-major matrix times point (with translation).
    [m[0][0] * v[0] + m[1][0] * v[1] + m[2][0] * v[2] + m[3][0],
     m[0][1] * v[0] + m[1][1] * v[1] + m[2][1] * v[2] + m[3][1],
     m[0][2] * v[0] + m[1][2] * v[1] + m[2][2] * v[2] + m[3][2]]
}
fn mul_mat3_m4_v3(m: &[[f32; 4]; 4], v: [f32; 3]) -> [f32; 3] {
    [m[0][0] * v[0] + m[1][0] * v[1] + m[2][0] * v[2],
     m[0][1] * v[0] + m[1][1] * v[1] + m[2][1] * v[2],
     m[0][2] * v[0] + m[1][2] * v[1] + m[2][2] * v[2]]
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FluidFlowSettings {
    pub ty: i32, pub behavior: i32, pub source: i32, pub flags: i32,
    pub density: f32, pub color: [f32; 3], pub fuel_amount: f32,
    pub temperature: f32, pub volume_density: f32, pub surface_distance: f32,
    pub particle_size: f32, pub subframes: i32,
    pub vel_multi: f32, pub vel_normal: f32, pub vel_random: f32,
    pub vel_coord: [f32; 3], pub texture_size: f32, pub texture_offset: f32,
    pub texture_type: i32, pub uvlayer_name: String, pub vgroup_density: i32,
    pub numverts: i32, pub has_mesh: bool, pub has_verts_old: bool,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FluidEffectorSettings {
    pub ty: i32, pub flags: i32, pub subframes: i32,
    pub surface_distance: f32, pub guide_mode: i32, pub vel_multi: f32,
    pub numverts: i32, pub has_mesh: bool, pub has_verts_old: bool,
}
pub const FLUID_EFFECTOR_TYPE_COLLISION: i32 = 0;
pub const FLUID_EFFECTOR_TYPE_GUIDE: i32 = 1;
pub const FLUID_EFFECTOR_GUIDE_MAX: i32 = 0;
pub const FLUID_EFFECTOR_GUIDE_MIN: i32 = 1;
pub const FLUID_EFFECTOR_GUIDE_AVERAGED: i32 = 3;
pub const FLUID_EFFECTOR_GUIDE_OVERRIDE: i32 = 2;
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FluidModifierData {
    pub ty: i32, pub time: i32,
    pub domain: Option<FluidDomainSettings>,
    pub flow: Option<FluidFlowSettings>,
    pub effector: Option<FluidEffectorSettings>,
}

// ---- Grid allocation ----
/// (Re)allocate the grid at `res`; a zero component frees it instead.
/// Returns whether a grid exists afterwards.
pub fn bke_fluid_reallocate_fluid(fds: &mut FluidDomainSettings,
                                  res: [i32; 3], free_old: bool) -> bool {
    if free_old { fds.fluid = None; }
    if res.iter().min().copied().unwrap_or(0) == 0 {
        fds.fluid = None;
    } else {
        fds.res_noise = [res[0] * fds.noise_scale, res[1] * fds.noise_scale,
                         res[2] * fds.noise_scale];
        fds.fluid = Some(FluidGrid::new(res, fds.noise_scale));
    }
    fds.fluid.is_some()
}
/// Reallocate at a new resolution/shift, copying overlapping field values
/// (base fields always; noise blocks when noise is enabled).
#[allow(clippy::too_many_arguments)]
pub fn bke_fluid_reallocate_copy_fluid(fds: &mut FluidDomainSettings,
    o_res: [i32; 3], n_res: [i32; 3], o_min: [i32; 3], n_min: [i32; 3],
    o_max: [i32; 3], o_shift: [i32; 3], n_shift: [i32; 3]) {
    let old = fds.fluid.take();
    let block_size = fds.noise_scale;
    let new_shift = [n_shift[0] - o_shift[0], n_shift[1] - o_shift[1],
                     n_shift[2] - o_shift[2]];
    bke_fluid_reallocate_fluid(fds, n_res, false);
    let (Some(old), Some(new)) = (old, fds.fluid.as_mut()) else { return };
    let o_total = o_res[0] * o_res[1] * o_res[2];
    let n_total = n_res[0] * n_res[1] * n_res[2];
    if o_total <= 1 || n_total <= 1 { return; }
    let use_noise = fds.flags & FLUID_DOMAIN_USE_NOISE != 0;
    for z in o_min[2]..o_max[2] {
        for y in o_min[1]..o_max[1] {
            for x in o_min[0]..o_max[0] {
                let (xo, yo, zo) = (x - o_min[0], y - o_min[1], z - o_min[2]);
                let (xn, yn, zn) = (x - n_min[0] - new_shift[0],
                                    y - n_min[1] - new_shift[1],
                                    z - n_min[2] - new_shift[2]);
                if xn < 0 || xn >= n_res[0] || yn < 0 || yn >= n_res[1]
                    || zn < 0 || zn >= n_res[2] { continue; }
                let io = manta_get_index(xo, o_res[0], yo, o_res[1], zo);
                let in_ = manta_get_index(xn, n_res[0], yn, n_res[1], zn);
                let copy = |dst: &mut [f32], src: &[f32]| {
                    if let (Some(d), Some(s)) = (dst.get_mut(in_), src.get(io)) {
                        *d = *s; } };
                copy(&mut new.density, &old.density);
                copy(&mut new.heat, &old.heat);
                copy(&mut new.flame, &old.flame);
                copy(&mut new.fuel, &old.fuel);
                copy(&mut new.react, &old.react);
                copy(&mut new.color_r, &old.color_r);
                copy(&mut new.color_g, &old.color_g);
                copy(&mut new.color_b, &old.color_b);
                copy(&mut new.vel_x, &old.vel_x);
                copy(&mut new.vel_y, &old.vel_y);
                copy(&mut new.vel_z, &old.vel_z);
                if use_noise {
                    copy(&mut new.texture_u, &old.texture_u);
                    copy(&mut new.texture_v, &old.texture_v);
                    copy(&mut new.texture_w, &old.texture_w);
                    copy(&mut new.texture_u2, &old.texture_u2);
                    copy(&mut new.texture_v2, &old.texture_v2);
                    copy(&mut new.texture_w2, &old.texture_w2);
                    for i in 0..block_size {
                        for j in 0..block_size {
                            for k in 0..block_size {
                                let big_o = manta_get_index(
                                    xo * block_size + i, old.noise_res[0],
                                    yo * block_size + j, old.noise_res[1],
                                    zo * block_size + k);
                                let big_n = manta_get_index(
                                    xn * block_size + i, new.noise_res[0],
                                    yn * block_size + j, new.noise_res[1],
                                    zn * block_size + k);
                                let copy_big = |dst: &mut [f32], src: &[f32]| {
                                    if let (Some(d), Some(s)) =
                                        (dst.get_mut(big_n), src.get(big_o)) {
                                        *d = *s; } };
                                copy_big(&mut new.noise_density, &old.noise_density);
                                copy_big(&mut new.noise_flame, &old.noise_flame);
                                copy_big(&mut new.noise_fuel, &old.noise_fuel);
                                copy_big(&mut new.noise_react, &old.noise_react);
                                copy_big(&mut new.noise_color_r, &old.noise_color_r);
                                copy_big(&mut new.noise_color_g, &old.noise_color_g);
                                copy_big(&mut new.noise_color_b, &old.noise_color_b);
                            } } }
                }
            } } }
}
// ---- Cache ----
/// Clear cache state for the outdated categories in `cache_map`; returns
/// the cache sub-directories upstream would delete from disk.
pub fn bke_fluid_cache_free(fds: &mut FluidDomainSettings, cache_map: i32)
    -> Vec<&'static str> {
    use cache_flag::*;
    let mut dirs = Vec::new();
    let mut flags = fds.cache_flag;
    if cache_map & OUTDATED_DATA != 0 {
        flags &= !(BAKING_DATA | BAKED_DATA | OUTDATED_DATA);
        dirs.extend([FLUID_DOMAIN_DIR_CONFIG, FLUID_DOMAIN_DIR_DATA,
                     FLUID_DOMAIN_DIR_SCRIPT]);
        fds.cache_frame_pause_data = 0;
    }
    if cache_map & OUTDATED_NOISE != 0 {
        flags &= !(BAKING_NOISE | BAKED_NOISE | OUTDATED_NOISE);
        dirs.push(FLUID_DOMAIN_DIR_NOISE);
        fds.cache_frame_pause_noise = 0;
    }
    if cache_map & OUTDATED_MESH != 0 {
        flags &= !(BAKING_MESH | BAKED_MESH | OUTDATED_MESH);
        dirs.push(FLUID_DOMAIN_DIR_MESH);
        fds.cache_frame_pause_mesh = 0;
    }
    if cache_map & OUTDATED_PARTICLES != 0 {
        flags &= !(BAKING_PARTICLES | BAKED_PARTICLES | OUTDATED_PARTICLES);
        dirs.push(FLUID_DOMAIN_DIR_PARTICLES);
        fds.cache_frame_pause_particles = 0;
    }
    if cache_map & OUTDATED_GUIDE != 0 {
        flags &= !(BAKING_GUIDE | BAKED_GUIDE | OUTDATED_GUIDE);
        dirs.push(FLUID_DOMAIN_DIR_GUIDE);
        fds.cache_frame_pause_guide = 0;
    }
    fds.cache_flag = flags;
    dirs
}
pub fn bke_fluid_cache_free_all(fds: &mut FluidDomainSettings) -> Vec<&'static str> {
    let cache_map = FLUID_DOMAIN_OUTDATED_DATA | FLUID_DOMAIN_OUTDATED_NOISE
        | FLUID_DOMAIN_OUTDATED_MESH | FLUID_DOMAIN_OUTDATED_PARTICLES
        | FLUID_DOMAIN_OUTDATED_GUIDE;
    bke_fluid_cache_free(fds, cache_map)
}
// ---- Domain setup ----
/// Convert a global position to domain cell space.
pub fn manta_pos_to_cell(fds: &FluidDomainSettings, pos: [f32; 3]) -> [f32; 3] {
    let p = mul_m4_v3(&fds.imat, pos);
    [(p[0] - fds.p0[0]) / fds.cell_size[0],
     (p[1] - fds.p0[1]) / fds.cell_size[1],
     (p[2] - fds.p0[2]) / fds.cell_size[2]]
}
/// Set domain bounds/resolution from mesh vertex positions and object scale.
/// `imat` (inverse object matrix) is supplied by the caller.
pub fn manta_set_domain_from_mesh(fds: &mut FluidDomainSettings,
    positions: &[[f32; 3]], object_scale: [f32; 3],
    imat: [[f32; 4]; 4], init_resolution: bool) {
    let res = fds.maxres;
    let mut min = [f32::MAX; 3];
    let mut max = [f32::MIN; 3];
    for p in positions {
        for i in 0..3 { min[i] = min[i].min(p[i]); max[i] = max[i].max(p[i]); } }
    fds.p0 = min;
    fds.p1 = max;
    fds.dx = 1.0 / res as f32;
    let mut size = [max[0] - min[0], max[1] - min[1], max[2] - min[2]];
    if init_resolution {
        fds.base_res = [0; 3];
        fds.cell_size = size;
    }
    for i in 0..3 {
        let scale = object_scale[i];
        size[i] = (size[i] * if scale.is_finite() { scale } else { 1.0 }).abs();
        if !size[i].is_finite() { size[i] = 1.0; }
    }
    fds.global_size = size;
    fds.dp0 = min;
    fds.imat = imat;
    // Prevent crash when initializing a plane as domain.
    if !init_resolution || size.iter().any(|s| *s < f32::EPSILON) { return; }
    let longest = if size[0] >= size[1].max(size[2]) { 0 }
                  else if size[1] >= size[0].max(size[2]) { 1 } else { 2 };
    let scale = res as f32 / size[longest];
    fds.scale = size[longest] / object_scale[longest].abs();
    for i in 0..3 {
        fds.base_res[i] = if i == longest { res }
            else { ((size[i] * scale + 0.5) as i32).max(4) };
        fds.cell_size[i] /= fds.base_res[i] as f32;
    }
}
pub fn update_final_gravity(fds: &mut FluidDomainSettings,
                            global_gravity: Option<[f32; 3]>) {
    let base = global_gravity.unwrap_or(fds.gravity);
    fds.gravity_final = [base[0] * fds.global_gravity_weight,
                         base[1] * fds.global_gravity_weight,
                         base[2] * fds.global_gravity_weight];
}
/// Domain initialization state (resolution, timing, shift) without the
/// solver allocation; returns the resolution to allocate.
pub fn fluid_modifier_init_domain(fds: &mut FluidDomainSettings,
                                  frames_per_second: f32) -> [i32; 3] {
    fds.shift = [0; 3];
    fds.shift_f = [0.5; 3];
    let res = if fds.ty == FLUID_DOMAIN_TYPE_GAS
        && fds.flags & FLUID_DOMAIN_USE_ADAPTIVE_DOMAIN != 0 {
        [1, 1, 1] // minimum res for adaptive init
    } else { fds.base_res };
    fds.res = res;
    fds.total_cells = res[0] * res[1] * res[2];
    fds.res_min = [0; 3];
    fds.res_max = res;
    // Frame length 0.1 is at 25 fps.
    fds.frame_length = DT_DEFAULT * (25.0 / frames_per_second) * fds.time_scale;
    fds.dt = fds.frame_length;
    fds.time_per_frame = 0.0;
    res
}
/// Pick a light position: first local (point) light wins, else first light.
pub fn get_light(lights: &[(bool, [f32; 3])]) -> Option<[f32; 3]> {
    let mut found = None;
    for &(is_local, pos) in lights {
        if is_local { return Some(pos); }
        if found.is_none() { found = Some(pos); }
    }
    found
}
pub fn clamp_bounds_in_domain(fds: &FluidDomainSettings, min: &mut [i32; 3],
    max: &mut [i32; 3], min_vel: Option<[f32; 3]>, max_vel: Option<[f32; 3]>,
    margin: i32, dt: f32) {
    for i in 0..3 {
        let adapt = if fds.flags & FLUID_DOMAIN_USE_ADAPTIVE_DOMAIN != 0 {
            fds.adapt_res } else { 0 };
        min[i] -= margin;
        max[i] += margin;
        if let Some(v) = min_vel { if v[i] < 0.0 { min[i] += (v[i] * dt).floor() as i32; } }
        if let Some(v) = max_vel { if v[i] > 0.0 { max[i] += (v[i] * dt).ceil() as i32; } }
        min[i] = min[i].clamp(-adapt, fds.base_res[i] + adapt);
        max[i] = max[i].clamp(-adapt, fds.base_res[i] + adapt);
    }
}
/// Dynamic modifier types that make an object non-static upstream.
pub const DYNAMIC_MODIFIER_TYPES: &[&str] = &[
    "Cloth", "DynamicPaint", "Explode", "Ocean", "ShapeKey", "Softbody", "Nodes"];
pub fn is_static_object(modifier_types: &[&str], rigidbody_active: bool,
                        moves_in_time: bool) -> bool {
    if modifier_types.iter().any(|t| DYNAMIC_MODIFIER_TYPES.contains(t)) {
        return false; }
    if rigidbody_active { return false; }
    !moves_in_time
}
// ---- Bounding-box maps ----
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FluidObjectBb {
    pub influence: Option<Vec<f32>>, pub velocity: Option<Vec<f32>>,
    pub distances: Vec<f32>, pub numobjs: Vec<f32>,
    pub min: [i32; 3], pub max: [i32; 3], pub res: [i32; 3],
    pub total_cells: usize, pub valid: bool,
}
impl FluidObjectBb {
    pub fn bound_insert(&mut self, point: [f32; 3]) {
        if !self.valid {
            for i in 0..3 {
                self.min[i] = point[i].floor() as i32;
                self.max[i] = point[i].ceil() as i32; }
            self.valid = true;
        } else {
            for i in 0..3 {
                if point[i] < self.min[i] as f32 {
                    self.min[i] = point[i].floor() as i32; }
                if point[i] > self.max[i] as f32 {
                    self.max[i] = point[i].ceil() as i32; } }
        }
    }
    pub fn allocate_data(&mut self, use_velocity: bool, use_influence: bool) {
        let res = [self.max[0] - self.min[0], self.max[1] - self.min[1],
                   self.max[2] - self.min[2]];
        if res.iter().any(|r| *r <= 0) { return; }
        self.res = res;
        self.total_cells = (res[0] * res[1] * res[2]) as usize;
        self.numobjs = vec![0.0; self.total_cells];
        self.influence = use_influence.then(|| vec![0.0; self.total_cells]);
        self.velocity = use_velocity.then(|| vec![0.0; 3 * self.total_cells]);
        self.distances = vec![f32::MAX; self.total_cells];
        self.valid = true;
    }
    pub fn free_data(&mut self) {
        self.numobjs.clear();
        self.influence = None;
        self.velocity = None;
        self.distances.clear();
    }
    fn index(&self, x: i32, y: i32, z: i32) -> Option<usize> {
        if x < self.min[0] || x >= self.max[0] || y < self.min[1]
            || y >= self.max[1] || z < self.min[2] || z >= self.max[2] {
            return None; }
        Some(manta_get_index(x - self.min[0], self.res[0],
                             y - self.min[1], self.res[1], z - self.min[2]))
    }
}
/// Combine `bb2` into `output` over the union bounds: numobjs/distances
/// take max/min, influence adds (scaled) or maxes, velocity is replaced.
pub fn bb_combine_maps(output: &mut FluidObjectBb, bb2: &FluidObjectBb,
                       additive: bool, sample_size: f32) {
    let bb1 = std::mem::take(output);
    for i in 0..3 {
        if bb1.valid {
            output.min[i] = bb1.min[i].min(bb2.min[i]);
            output.max[i] = bb1.max[i].max(bb2.max[i]);
        } else {
            output.min[i] = bb2.min[i];
            output.max[i] = bb2.max[i];
        }
    }
    output.allocate_data(bb1.velocity.is_some() || bb2.velocity.is_some(),
                         bb1.influence.is_some() || bb2.influence.is_some());
    for x in output.min[0]..output.max[0] {
        for y in output.min[1]..output.max[1] {
            for z in output.min[2]..output.max[2] {
                let Some(index_out) = output.index(x, y, z) else { continue };
                if let Some(index_in) = bb1.index(x, y, z) {
                    output.numobjs[index_out] = bb1.numobjs[index_in];
                    if let (Some(o), Some(i)) =
                        (&mut output.influence, &bb1.influence) {
                        o[index_out] = i[index_in]; }
                    output.distances[index_out] = bb1.distances[index_in];
                    if let (Some(o), Some(i)) = (&mut output.velocity, &bb1.velocity) {
                        o[index_out * 3..index_out * 3 + 3]
                            .copy_from_slice(&i[index_in * 3..index_in * 3 + 3]); }
                }
                if let Some(index_in) = bb2.index(x, y, z) {
                    output.numobjs[index_out] =
                        output.numobjs[index_out].max(bb2.numobjs[index_in]);
                    if let (Some(o), Some(i)) =
                        (&mut output.influence, &bb2.influence) {
                        if additive { o[index_out] += i[index_in] * sample_size; }
                        else { o[index_out] = o[index_out].max(i[index_in]); } }
                    output.distances[index_out] =
                        output.distances[index_out].min(bb2.distances[index_in]);
                    if let (Some(o), Some(i)) = (&mut output.velocity, &bb2.velocity) {
                        o[index_out * 3..index_out * 3 + 3]
                            .copy_from_slice(&i[index_in * 3..index_in * 3 + 3]); }
                }
            } } }
}
// ---- Field application ----
pub fn apply_effector_fields(index: usize, src_distance: f32,
    dest_phi_in: Option<&mut [f32]>, src_numobjs: f32,
    dest_numobjs: Option<&mut [f32]>, src_vel: [f32; 3],
    dest_vel: Option<(&mut [f32], &mut [f32], &mut [f32])>) {
    if let Some(phi) = dest_phi_in {
        phi[index] = phi[index].min(src_distance); }
    if let Some(numobjs) = dest_numobjs {
        if src_numobjs > 0.0 { numobjs[index] += 1.0; } }
    if let Some((vx, vy, vz)) = dest_vel {
        if src_numobjs > 0.0 {
            vx[index] += src_vel[0];
            vy[index] += src_vel[1];
            vz[index] += src_vel[2]; } }
}
/// Guide/collision velocity blending for one cell (upstream
/// `update_velocities` tail; BVH nearest-point search omitted).
pub fn blend_effector_velocity(fes: &FluidEffectorSettings,
                               current: [f32; 3], hit_vel: [f32; 3]) -> [f32; 3] {
    if fes.ty == FLUID_EFFECTOR_TYPE_GUIDE {
        let hit = [hit_vel[0] * fes.vel_multi, hit_vel[1] * fes.vel_multi,
                   hit_vel[2] * fes.vel_multi];
        match fes.guide_mode {
            FLUID_EFFECTOR_GUIDE_AVERAGED =>
                [(current[0] + hit[0]) * 0.5, (current[1] + hit[1]) * 0.5,
                 (current[2] + hit[2]) * 0.5],
            FLUID_EFFECTOR_GUIDE_OVERRIDE => hit,
            FLUID_EFFECTOR_GUIDE_MIN =>
                [hit[0].abs().min(current[0].abs()),
                 hit[1].abs().min(current[1].abs()),
                 hit[2].abs().min(current[2].abs())],
            _ => [hit[0].abs().max(current[0].abs()),
                  hit[1].abs().max(current[1].abs()),
                  hit[2].abs().max(current[2].abs())],
        }
    } else {
        hit_vel // collision
    }
}
#[allow(clippy::too_many_arguments)]
pub fn apply_outflow_fields(index: usize, distance_value: f32,
    density: Option<&mut [f32]>, heat: Option<&mut [f32]>,
    fuel: Option<&mut [f32]>, react: Option<&mut [f32]>,
    color: Option<(&mut [f32], &mut [f32], &mut [f32])>,
    phiout: Option<&mut [f32]>) {
    if let Some(phi) = phiout { phi[index] = phi[index].min(distance_value); }
    if let Some(d) = density { d[index] = 0.0; }
    if let Some(h) = heat { h[index] = 0.0; }
    if let Some(f) = fuel { f[index] = 0.0; }
    if let Some(r) = react { r[index] = 0.0; }
    if let Some((r, g, b)) = color {
        r[index] = 0.0; g[index] = 0.0; b[index] = 0.0; }
}
fn add_if_lower(a: f32, b: f32) -> f32 {
    if b > 0.0 { (a + b).min(a.max(b)) } else { (a + b).max(a.min(b)) }
}
/// Inflow application on the grid's `_in` companion fields, modelled as a
/// second grid. Mirrors upstream absolute/additive modes and clamps.
pub fn apply_inflow_fields(ffs: &FluidFlowSettings, emission_value: f32,
    distance_value: f32, index: usize,
    fields: &FluidGrid, fields_in: &mut FluidGrid,
    phi_in: Option<&mut [f32]>, emission_in: Option<&mut [f32]>) {
    if let Some(phi) = phi_in { phi[index] = phi[index].min(distance_value); }
    if let Some(emission) = emission_in {
        emission[index] = emission[index].max(emission_value); }
    let absolute_flow = ffs.flags & FLUID_FLOW_ABSOLUTE != 0;
    let dens_old = fields.density[index];
    let dens_flow = if ffs.ty == FLUID_FLOW_TYPE_FIRE { 0.0 }
                    else { emission_value * ffs.density };
    let fuel_flow = emission_value * ffs.fuel_amount;
    if emission_value > 0.0 {
        fields_in.heat[index] = add_if_lower(fields.heat[index], ffs.temperature);
    }
    if absolute_flow {
        if ffs.ty != FLUID_FLOW_TYPE_FIRE && dens_flow > fields.density[index] {
            fields_in.density[index] = fields_in.density[index].max(dens_flow); }
        if ffs.ty != FLUID_FLOW_TYPE_SMOKE && fuel_flow != 0.0
            && fuel_flow > fields.fuel[index] {
            fields_in.fuel[index] = fields_in.fuel[index].max(fuel_flow); }
    } else {
        if ffs.ty != FLUID_FLOW_TYPE_FIRE {
            fields_in.density[index] =
                (fields_in.density[index] + dens_flow).clamp(0.0, 1.0); }
        if ffs.ty != FLUID_FLOW_TYPE_SMOKE && ffs.fuel_amount != 0.0 {
            fields_in.fuel[index] =
                (fields_in.fuel[index] + fuel_flow).clamp(0.0, 10.0); }
    }
    if dens_flow != 0.0 {
        let total_dens = fields.density[index] / (dens_old + dens_flow);
        fields_in.color_r[index] =
            (fields.color_r[index] + ffs.color[0] * dens_flow) * total_dens;
        fields_in.color_g[index] =
            (fields.color_g[index] + ffs.color[1] * dens_flow) * total_dens;
        fields_in.color_b[index] =
            (fields.color_b[index] + ffs.color[2] * dens_flow) * total_dens;
    }
    let value = 1.0 - (1.0 - emission_value).powi(2);
    if fields_in.fuel[index] > f32::EPSILON && value > fields.react[index] {
        let f = fuel_flow / fields_in.fuel[index];
        fields_in.react[index] =
            (value * f + (1.0 - f) * fields.react[index]).clamp(0.0, value);
    }
}
// ---- Transparency (Bresenham shadow rays) ----
pub fn calc_voxel_transp(result: &mut [f32], input: &[f32], res: [i32; 3],
                         pixel: [i32; 3], t_ray: &mut f32, correct: f32) -> f32 {
    let index = manta_get_index(pixel[0], res[0], pixel[1], res[1], pixel[2]);
    *t_ray *= (input[index] * correct).exp();
    if result[index] < 0.0 { result[index] = *t_ray; }
    *t_ray
}
/// 3D Bresenham walk from `start` to `end`, applying `calc_voxel_transp`
/// per voxel until the ray is extinguished.
pub fn bresenham_line_3d(start: [i32; 3], end: [i32; 3], t_ray: &mut f32,
                         result: &mut [f32], input: &[f32], res: [i32; 3],
                         correct: f32) {
    let mut pixel = start;
    let d = [end[0] - start[0], end[1] - start[1], end[2] - start[2]];
    let inc = [if d[0] < 0 { -1 } else { 1 }, if d[1] < 0 { -1 } else { 1 },
               if d[2] < 0 { -1 } else { 1 }];
    let l = [d[0].abs(), d[1].abs(), d[2].abs()];
    let d2 = [l[0] << 1, l[1] << 1, l[2] << 1];
    // Dominant axis first, as upstream's three cases.
    let axis = if l[0] >= l[1] && l[0] >= l[2] { 0 }
               else if l[1] >= l[0] && l[1] >= l[2] { 1 } else { 2 };
    let (a, b) = match axis { 0 => (1, 2), 1 => (0, 2), _ => (1, 0) };
    let mut err1 = d2[a] - l[axis];
    let mut err2 = d2[b] - l[axis];
    for _ in 0..l[axis] {
        if calc_voxel_transp(result, input, res, pixel, t_ray, correct)
            <= f32::EPSILON { break; }
        if err1 > 0 { pixel[a] += inc[a]; err1 -= d2[axis]; }
        if err2 > 0 { pixel[b] += inc[b]; err2 -= d2[axis]; }
        err1 += d2[a];
        err2 += d2[b];
        pixel[axis] += inc[axis];
    }
    calc_voxel_transp(result, input, res, pixel, t_ray, correct);
}
// ---- Sampling ----
fn voxel_sample_trilinear(field: &[f32], res: [i32; 3], pos: [f32; 3]) -> f32 {
    let coord = [pos[0] * res[0] as f32 - 0.5, pos[1] * res[1] as f32 - 0.5,
                 pos[2] * res[2] as f32 - 0.5];
    let base = [coord[0].floor() as i32, coord[1].floor() as i32,
                coord[2].floor() as i32];
    let frac = [coord[0] - base[0] as f32, coord[1] - base[1] as f32,
                coord[2] - base[2] as f32];
    let mut sum = 0.0;
    for dz in 0..2 { for dy in 0..2 { for dx in 0..2 {
        let c = [(base[0] + dx).clamp(0, res[0] - 1),
                 (base[1] + dy).clamp(0, res[1] - 1),
                 (base[2] + dz).clamp(0, res[2] - 1)];
        let w = (if dx == 0 { 1.0 - frac[0] } else { frac[0] })
            * (if dy == 0 { 1.0 - frac[1] } else { frac[1] })
            * (if dz == 0 { 1.0 - frac[2] } else { frac[2] });
        sum += w * field[manta_get_index(c[0], res[0], c[1], res[1], c[2])];
    } } }
    sum
}
/// Velocity at a global position in Blender units; returns max(density,
/// fuel), -1 outside the domain, 0 outside the adaptive active area.
pub fn bke_fluid_get_velocity_at(fds: &FluidDomainSettings, position: [f32; 3],
                                 velocity: &mut [f32; 3]) -> f32 {
    *velocity = [0.0; 3];
    let Some(grid) = &fds.fluid else { return -1.0 };
    let time_mult = 25.0 * DT_DEFAULT;
    let size_mult = fds.global_size.iter().copied().fold(f32::MIN, f32::max)
        / fds.base_res.iter().copied().max().unwrap_or(1) as f32;
    let mut pos = manta_pos_to_cell(fds, position);
    for i in 0..3 {
        if pos[i] < fds.res_min[i] as f32 || pos[i] > fds.res_max[i] as f32 {
            return -1.0; } }
    for i in 0..3 {
        pos[i] = (pos[i] - fds.res_min[i] as f32) / fds.res[i] as f32; }
    if fds.ty == FLUID_DOMAIN_TYPE_GAS
        && fds.flags & FLUID_DOMAIN_USE_ADAPTIVE_DOMAIN != 0
        && pos.iter().any(|p| *p < 0.0 || *p > 1.0) {
        return 0.0; }
    let mut vel = [voxel_sample_trilinear(&grid.vel_x, fds.res, pos),
                   voxel_sample_trilinear(&grid.vel_y, fds.res, pos),
                   voxel_sample_trilinear(&grid.vel_z, fds.res, pos)];
    for v in &mut vel { *v *= size_mult * time_mult; }
    let vel_mag = (vel[0] * vel[0] + vel[1] * vel[1] + vel[2] * vel[2]).sqrt();
    let rotated = mul_mat3_m4_v3(&fds.obmat, vel);
    let len = (rotated[0] * rotated[0] + rotated[1] * rotated[1]
               + rotated[2] * rotated[2]).sqrt();
    if len > 0.0 {
        *velocity = [rotated[0] / len * vel_mag, rotated[1] / len * vel_mag,
                     rotated[2] / len * vel_mag]; }
    let density = voxel_sample_trilinear(&grid.density, fds.res, pos);
    let fuel = if grid.has_fuel {
        voxel_sample_trilinear(&grid.fuel, fds.res, pos) } else { 0.0 };
    density.max(fuel)
}
pub fn bke_fluid_get_data_flags(fds: &FluidDomainSettings) -> i32 {
    let mut flags = 0;
    if let Some(grid) = &fds.fluid {
        if grid.has_heat { flags |= FLUID_DOMAIN_ACTIVE_HEAT; }
        if grid.has_fuel { flags |= FLUID_DOMAIN_ACTIVE_FIRE; }
        if grid.has_colors { flags |= FLUID_DOMAIN_ACTIVE_COLORS; }
    }
    flags
}
// ---- Particle system descriptors ----
#[derive(Clone, Debug, PartialEq)]
pub struct FluidParticleSystem {
    pub settings_name: String, pub system_name: String, pub modifier_name: String,
    pub particle_type: i32, pub totpart: i32, pub draw_size: f32,
    pub draw_as: &'static str,
}
pub const PART_FLUID_BUBBLE: i32 = 6;
pub const PART_FLUID_FOAM: i32 = 7;
pub fn bke_fluid_particle_system_create(pset_name: &str, parts_name: &str,
    psys_name: &str, particle_type: i32) -> FluidParticleSystem {
    FluidParticleSystem {
        settings_name: pset_name.into(), system_name: parts_name.into(),
        modifier_name: psys_name.into(), particle_type, totpart: 0,
        draw_size: 0.01,
        draw_as: match particle_type {
            PART_FLUID_BUBBLE => "CIRC", PART_FLUID_FOAM => "CROSS", _ => "DOT" },
    }
}
pub fn bke_fluid_particle_system_destroy(systems: &mut Vec<FluidParticleSystem>,
                                         particle_type: i32) {
    systems.retain(|s| s.particle_type != particle_type);
}
// ---- Public data access API (also without WITH_FLUID) ----
pub fn bke_fluid_cache_startframe_set(settings: &mut FluidDomainSettings, value: i32) {
    settings.cache_frame_start = if value > settings.cache_frame_end {
        settings.cache_frame_end } else { value };
}
pub fn bke_fluid_cache_endframe_set(settings: &mut FluidDomainSettings, value: i32) {
    settings.cache_frame_end = if value < settings.cache_frame_start {
        settings.cache_frame_start } else { value };
}
pub fn bke_fluid_cachetype_mesh_set(settings: &mut FluidDomainSettings, format: i32) {
    if format != settings.cache_mesh_format { settings.cache_mesh_format = format; } }
pub fn bke_fluid_cachetype_data_set(settings: &mut FluidDomainSettings, format: i32) {
    if format != settings.cache_data_format { settings.cache_data_format = format; } }
pub fn bke_fluid_cachetype_particle_set(settings: &mut FluidDomainSettings, format: i32) {
    if format != settings.cache_particle_format {
        settings.cache_particle_format = format; } }
pub fn bke_fluid_cachetype_noise_set(settings: &mut FluidDomainSettings, format: i32) {
    if format != settings.cache_noise_format { settings.cache_noise_format = format; } }
pub fn bke_fluid_collisionextents_set(settings: &mut FluidDomainSettings,
                                      value: i32, clear: bool) {
    if clear { settings.border_collisions &= !value; }
    else { settings.border_collisions |= value; }
}
pub fn bke_fluid_particles_set(settings: &mut FluidDomainSettings,
                               value: i32, clear: bool) {
    if clear { settings.particle_type &= !value; }
    else { settings.particle_type |= value; }
}
/// Gas domains are open (wire display), liquid domains closed (solid).
/// Returns the object draw type to apply.
pub fn bke_fluid_domain_type_set(settings: &mut FluidDomainSettings, ty: i32) -> i16 {
    let borders = FLUID_DOMAIN_BORDER_FRONT | FLUID_DOMAIN_BORDER_BACK
        | FLUID_DOMAIN_BORDER_RIGHT | FLUID_DOMAIN_BORDER_LEFT
        | FLUID_DOMAIN_BORDER_TOP | FLUID_DOMAIN_BORDER_BOTTOM;
    let draw_type = if ty == FLUID_DOMAIN_TYPE_GAS {
        bke_fluid_collisionextents_set(settings, borders, true);
        OB_WIRE
    } else if ty == FLUID_DOMAIN_TYPE_LIQUID {
        bke_fluid_collisionextents_set(settings, borders, false);
        OB_SOLID
    } else { 0 };
    settings.ty = ty;
    draw_type
}
pub fn bke_fluid_flow_behavior_set(settings: &mut FluidFlowSettings, behavior: i32) {
    settings.behavior = behavior;
}
pub fn bke_fluid_flow_type_set(settings: &mut FluidFlowSettings, ty: i32) {
    let behavior = if ty == FLUID_FLOW_TYPE_LIQUID {
        FLUID_FLOW_BEHAVIOR_GEOMETRY } else { FLUID_FLOW_BEHAVIOR_INFLOW };
    bke_fluid_flow_behavior_set(settings, behavior);
    settings.ty = ty;
}
pub fn bke_fluid_effector_type_set(settings: &mut FluidEffectorSettings, ty: i32) {
    settings.ty = ty;
}
pub fn bke_fluid_fields_sanitize(settings: &mut FluidDomainSettings) {
    if settings.ty == FLUID_DOMAIN_TYPE_GAS {
        if matches!(settings.coba_field, FLUID_DOMAIN_FIELD_PHI
            | FLUID_DOMAIN_FIELD_PHI_IN | FLUID_DOMAIN_FIELD_PHI_OUT
            | FLUID_DOMAIN_FIELD_PHI_OBSTACLE) {
            settings.coba_field = FLUID_DOMAIN_FIELD_DENSITY; }
        if settings.openvdb_data_depth == VDB_PRECISION_MINI_FLOAT {
            settings.openvdb_data_depth = VDB_PRECISION_HALF_FLOAT; }
    } else if settings.ty == FLUID_DOMAIN_TYPE_LIQUID {
        if matches!(settings.coba_field, FLUID_DOMAIN_FIELD_COLOR_R
            | FLUID_DOMAIN_FIELD_COLOR_G | FLUID_DOMAIN_FIELD_COLOR_B
            | FLUID_DOMAIN_FIELD_DENSITY | FLUID_DOMAIN_FIELD_FLAME
            | FLUID_DOMAIN_FIELD_FUEL | FLUID_DOMAIN_FIELD_HEAT) {
            settings.coba_field = FLUID_DOMAIN_FIELD_PHI; }
    }
}
// ---- Modifier data API ----
fn fluid_modifier_free_domain(fmd: &mut FluidModifierData) { fmd.domain = None; }
fn fluid_modifier_free_flow(fmd: &mut FluidModifierData) { fmd.flow = None; }
fn fluid_modifier_free_effector(fmd: &mut FluidModifierData) { fmd.effector = None; }
pub fn bke_fluid_modifier_reset(fmd: &mut FluidModifierData) {
    if let Some(domain) = &mut fmd.domain {
        domain.fluid = None;
        fmd.time = -1;
        domain.total_cells = 0;
        domain.active_fields = 0;
    } else if let Some(flow) = &mut fmd.flow {
        flow.has_verts_old = false;
        flow.numverts = 0;
        flow.flags &= !FLUID_FLOW_NEEDS_UPDATE;
    } else if let Some(effector) = &mut fmd.effector {
        effector.has_verts_old = false;
        effector.numverts = 0;
        effector.flags &= !FLUID_EFFECTOR_NEEDS_UPDATE;
    }
}
pub fn bke_fluid_modifier_free(fmd: &mut FluidModifierData) {
    fluid_modifier_free_domain(fmd);
    fluid_modifier_free_flow(fmd);
    fluid_modifier_free_effector(fmd);
}
static CACHE_NAME_COUNTER: std::sync::atomic::AtomicI32 =
    std::sync::atomic::AtomicI32::new(1);
fn hash_int(value: i32) -> u32 {
    // BLI_hash_int-style avalanche (exact upstream hash not reproduced).
    let mut h = value as u32;
    h ^= h >> 16; h = h.wrapping_mul(0x85eb_ca6b);
    h ^= h >> 13; h = h.wrapping_mul(0xc2b2_ae35); h ^= h >> 16;
    h
}
pub fn bke_fluid_cache_new_name_for_current_session() -> String {
    let counter = CACHE_NAME_COUNTER
        .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    format!("{FLUID_DOMAIN_DIR_DEFAULT}_{:x}", hash_int(counter))
}
pub fn bke_fluid_modifier_create_type_data(fmd: &mut FluidModifierData) {
    if fmd.ty & MOD_FLUID_TYPE_DOMAIN != 0 {
        fluid_modifier_free_domain(fmd);
        let mut domain = FluidDomainSettings::default();
        domain.cache_directory = format!("//{}",
            bke_fluid_cache_new_name_for_current_session());
        fmd.domain = Some(domain);
    } else if fmd.ty & MOD_FLUID_TYPE_FLOW != 0 {
        fluid_modifier_free_flow(fmd);
        fmd.flow = Some(FluidFlowSettings::default());
    } else if fmd.ty & MOD_FLUID_TYPE_EFFEC != 0 {
        fluid_modifier_free_effector(fmd);
        fmd.effector = Some(FluidEffectorSettings::default());
    }
}
/// Copy modifier settings into a fresh type-data block (runtime grid and
/// caches are not copied, as upstream).
pub fn bke_fluid_modifier_copy(fmd: &FluidModifierData) -> FluidModifierData {
    let mut target = FluidModifierData { ty: fmd.ty, time: fmd.time,
                                         ..FluidModifierData::default() };
    bke_fluid_modifier_create_type_data(&mut target);
    if let (Some(src), Some(dst)) = (&fmd.domain, &mut target.domain) {
        let cache_directory = dst.cache_directory.clone();
        *dst = src.clone();
        dst.fluid = None;
        dst.cache_directory = cache_directory;
    }
    if let (Some(src), Some(dst)) = (&fmd.flow, &mut target.flow) {
        *dst = src.clone();
        dst.has_mesh = false;
        dst.has_verts_old = false;
        dst.numverts = 0;
    }
    if let (Some(src), Some(dst)) = (&fmd.effector, &mut target.effector) {
        *dst = src.clone();
        dst.has_mesh = false;
        dst.has_verts_old = false;
        dst.numverts = 0;
    }
    target
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn domain_setup_and_sampling() {
        let mut fds = FluidDomainSettings::default();
        fds.maxres = 8;
        manta_set_domain_from_mesh(&mut fds,
            &[[0.0, 0.0, 0.0], [2.0, 1.0, 1.0]], [1.0; 3], identity4(), true);
        assert_eq!(fds.base_res, [8, 4, 4]);
        let res = fluid_modifier_init_domain(&mut fds, 25.0);
        assert_eq!(res, [8, 4, 4]);
        assert!(bke_fluid_reallocate_fluid(&mut fds, res, false));
        fds.fluid.as_mut().unwrap().density.iter_mut().for_each(|d| *d = 0.5);
        fds.fluid.as_mut().unwrap().vel_x.iter_mut().for_each(|v| *v = 1.0);
        let mut velocity = [0.0; 3];
        let density = bke_fluid_get_velocity_at(&fds, [1.0, 0.5, 0.5], &mut velocity);
        assert!((density - 0.5).abs() < 1e-6);
        assert!(velocity[0] > 0.0);
        assert_eq!(bke_fluid_get_velocity_at(&fds, [9.0, 0.5, 0.5], &mut velocity), -1.0);
        assert!(!bke_fluid_reallocate_fluid(&mut fds, [0, 4, 4], true)); }
    #[test] fn setters_sanitize_cache() {
        let mut fds = FluidDomainSettings::default();
        bke_fluid_cache_startframe_set(&mut fds, 999);
        assert_eq!(fds.cache_frame_start, fds.cache_frame_end);
        assert_eq!(bke_fluid_domain_type_set(&mut fds, FLUID_DOMAIN_TYPE_LIQUID),
                   OB_SOLID);
        assert!(fds.border_collisions & FLUID_DOMAIN_BORDER_BOTTOM != 0);
        fds.coba_field = FLUID_DOMAIN_FIELD_DENSITY;
        bke_fluid_fields_sanitize(&mut fds);
        assert_eq!(fds.coba_field, FLUID_DOMAIN_FIELD_PHI);
        fds.cache_flag = cache_flag::BAKED_DATA | FLUID_DOMAIN_OUTDATED_DATA;
        let dirs = bke_fluid_cache_free(&mut fds, FLUID_DOMAIN_OUTDATED_DATA);
        assert_eq!(dirs.len(), 3);
        assert_eq!(fds.cache_flag, 0);
        let mut flow = FluidFlowSettings::default();
        bke_fluid_flow_type_set(&mut flow, FLUID_FLOW_TYPE_LIQUID);
        assert_eq!(flow.behavior, FLUID_FLOW_BEHAVIOR_GEOMETRY); }
    #[test] fn bb_and_fields() {
        let mut bb = FluidObjectBb::default();
        bb.bound_insert([0.2, 0.2, 0.2]);
        bb.bound_insert([2.8, 1.5, 0.9]);
        assert_eq!(bb.min, [0, 0, 0]);
        assert_eq!(bb.max, [3, 2, 1]);
        bb.allocate_data(true, true);
        assert_eq!(bb.total_cells, 6);
        let mut other = FluidObjectBb::default();
        other.bound_insert([2.0, 0.0, 0.0]);
        other.bound_insert([4.0, 1.0, 1.0]);
        other.allocate_data(false, true);
        other.influence.as_mut().unwrap().iter_mut().for_each(|v| *v = 2.0);
        bb_combine_maps(&mut bb, &other, true, 0.5);
        assert_eq!(bb.max[0], 4);
        assert!(bb.influence.unwrap().iter().any(|v| *v == 1.0));
        let mut phi = vec![PHI_MAX; 4];
        let mut numobjs = vec![0.0; 4];
        apply_effector_fields(1, 0.25, Some(&mut phi), 1.0,
                              Some(&mut numobjs), [1.0, 0.0, 0.0], None);
        assert_eq!(phi[1], 0.25);
        assert_eq!(numobjs[1], 1.0);
        let mut result = vec![-1.0; 8];
        let input = vec![1.0; 8];
        let mut t_ray = 1.0;
        bresenham_line_3d([0, 0, 0], [1, 0, 0], &mut t_ray, &mut result,
                          &input, [2, 2, 2], -0.5);
        assert!(t_ray < 1.0 && result[0] > 0.0); }
    #[test] fn modifier_data_lifecycle() {
        let mut fmd = FluidModifierData { ty: MOD_FLUID_TYPE_DOMAIN,
                                          ..FluidModifierData::default() };
        bke_fluid_modifier_create_type_data(&mut fmd);
        assert!(fmd.domain.is_some());
        let copied = bke_fluid_modifier_copy(&fmd);
        assert!(copied.domain.is_some());
        bke_fluid_modifier_reset(&mut fmd);
        assert_eq!(fmd.time, -1);
        bke_fluid_modifier_free(&mut fmd);
        assert!(fmd.domain.is_none());
        assert!(is_static_object(&[], false, false));
        assert!(!is_static_object(&["Cloth"], false, false)); } }

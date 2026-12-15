//! Rust port of upstream Blender file
//! `source/blender/blenkernel/intern/effect.cc`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified).
//! Force-field effectors: weights, `PartDeflect` defaults, effector
//! relevance/relations, falloff (sphere/tube/cone), visibility,
//! closest-surface queries, physical/texture effector forces applied
//! to points, and the simulation debug-data store.
//! Omissions: depsgraph/collection traversal is caller-supplied
//! object lists; curve-guide and boid steering are pass-through
//! (their data comes from curve/boid systems); texture and fluid
//! sampling are caller-supplied values; turbulence uses a local
//! value-noise stand-in; surface/points shapes use supplied
//! triangles/points instead of evaluated meshes + BVH.

use std::collections::HashMap;

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/effect.cc";
pub const ORIGINAL_LINES: u32 = 1423;
pub const STATUS: &str = "written-partial";

pub type Float3 = [f32; 3];

pub const PFIELD_NULL: i32 = 0;
pub const PFIELD_FORCE: i32 = 1;
pub const PFIELD_VORTEX: i32 = 2;
pub const PFIELD_MAGNET: i32 = 3;
pub const PFIELD_WIND: i32 = 4;
pub const PFIELD_GUIDE: i32 = 5;
pub const PFIELD_TEXTURE: i32 = 6;
pub const PFIELD_HARMONIC: i32 = 7;
pub const PFIELD_CHARGE: i32 = 8;
pub const PFIELD_LENNARDJ: i32 = 9;
pub const PFIELD_BOID: i32 = 10;
pub const PFIELD_TURBULENCE: i32 = 11;
pub const PFIELD_DRAG: i32 = 12;
pub const PFIELD_FLUIDFLOW: i32 = 13;
pub const NUM_PFIELD_TYPES: usize = 14;

pub const PFIELD_USEMAX: i32 = 1 << 0;
pub const PFIELD_TEX_OBJECT: i32 = 1 << 6;
pub const PFIELD_USEMIN: i32 = 1 << 8;
pub const PFIELD_USEMAXR: i32 = 1 << 9;
pub const PFIELD_USEMINR: i32 = 1 << 10;
pub const PFIELD_VISIBILITY: i32 = 1 << 13;
pub const PFIELD_DO_LOCATION: i32 = 1 << 14;
pub const PFIELD_DO_ROTATION: i32 = 1 << 15;
pub const PFIELD_GRAVITATION: i32 = 1 << 18;
pub const PFIELD_CLOTH_USE_CULLING: i32 = 1 << 19;

pub const PFIELD_FALL_SPHERE: i32 = 0;
pub const PFIELD_FALL_TUBE: i32 = 1;
pub const PFIELD_FALL_CONE: i32 = 2;

pub const PFIELD_SHAPE_POINT: i32 = 0;
pub const PFIELD_SHAPE_PLANE: i32 = 1;
pub const PFIELD_SHAPE_SURFACE: i32 = 2;
pub const PFIELD_SHAPE_POINTS: i32 = 3;
pub const PFIELD_SHAPE_LINE: i32 = 4;

pub const PFIELD_Z_BOTH: i32 = 0;
pub const PFIELD_Z_POS: i32 = 1;
pub const PFIELD_Z_NEG: i32 = 2;

pub const PFIELD_TEX_RGB: i32 = 0;
pub const PFIELD_TEX_GRAD: i32 = 1;
pub const PFIELD_TEX_CURL: i32 = 2;

#[derive(Clone, Debug, PartialEq)]
pub struct EffectorWeights {
    pub weight: [f32; NUM_PFIELD_TYPES],
    pub global_gravity: f32,
    pub group: Option<String>,
    pub flag: i32,
}

/// All weights 1, gravity 1, optional collection group.
pub fn bke_effector_add_weights(group: Option<String>) -> EffectorWeights {
    EffectorWeights {
        weight: [1.0; NUM_PFIELD_TYPES],
        global_gravity: 1.0,
        group,
        flag: 0,
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PartDeflect {
    pub flag: i32,
    pub forcefield: i32,
    pub falloff: i32,
    pub shape: i32,
    pub tex_mode: i32,
    pub zdir: i32,
    pub f_strength: f32,
    pub f_damp: f32,
    pub f_flow: f32,
    pub f_size: f32,
    pub f_noise: f32,
    pub f_power: f32,
    pub f_power_r: f32,
    pub f_wind_factor: f32,
    pub mindist: f32,
    pub maxdist: f32,
    pub minrad: f32,
    pub maxrad: f32,
    pub seed: u32,
    pub pdef_sbdamp: f32,
    pub pdef_sbift: f32,
    pub pdef_sboft: f32,
    pub pdef_cfrict: f32,
    pub has_texture: bool,
    pub tex_nabla: f32,
}

impl Default for PartDeflect {
    fn default() -> Self {
        Self {
            flag: 0,
            forcefield: PFIELD_NULL,
            falloff: PFIELD_FALL_SPHERE,
            shape: PFIELD_SHAPE_POINT,
            tex_mode: PFIELD_TEX_RGB,
            zdir: PFIELD_Z_BOTH,
            f_strength: 0.0,
            f_damp: 0.0,
            f_flow: 0.0,
            f_size: 0.0,
            f_noise: 0.0,
            f_power: 0.0,
            f_power_r: 0.0,
            f_wind_factor: 0.0,
            mindist: 0.0,
            maxdist: 0.0,
            minrad: 0.0,
            maxrad: 0.0,
            seed: 0,
            pdef_sbdamp: 0.0,
            pdef_sbift: 0.0,
            pdef_sboft: 0.0,
            pdef_cfrict: 0.0,
            has_texture: false,
            tex_nabla: 0.0,
        }
    }
}

/// New force field with upstream defaults (`seed` from the caller,
/// upstream derives it from the current time).
pub fn bke_partdeflect_new(forcefield: i32, seed: u32) -> PartDeflect {
    let mut pd = PartDeflect {
        forcefield,
        pdef_sbdamp: 0.1,
        pdef_sbift: 0.2,
        pdef_sboft: 0.02,
        pdef_cfrict: 5.0,
        seed: (seed + 1) % 128,
        f_strength: 1.0,
        f_damp: 1.0,
        ..Default::default()
    };
    match forcefield {
        PFIELD_VORTEX => pd.shape = PFIELD_SHAPE_PLANE,
        PFIELD_WIND => {
            pd.shape = PFIELD_SHAPE_PLANE;
            pd.f_flow = 1.0;
            pd.f_wind_factor = 1.0;
        }
        PFIELD_TEXTURE => pd.f_size = 1.0,
        PFIELD_FLUIDFLOW => pd.f_flow = 1.0,
        _ => {}
    }
    pd.flag = PFIELD_DO_LOCATION | PFIELD_DO_ROTATION | PFIELD_CLOTH_USE_CULLING;
    pd
}

pub fn bke_partdeflect_copy(pd: Option<&PartDeflect>) -> Option<PartDeflect> {
    pd.cloned()
}

/* ------------------------------------------------------------------ */
/* Relevance / relations / effector creation                           */

fn is_effector_enabled(pd: &PartDeflect, use_rotation: bool) -> bool {
    match pd.forcefield {
        PFIELD_BOID | PFIELD_GUIDE => true,
        PFIELD_TEXTURE => pd.flag & PFIELD_DO_LOCATION != 0 && pd.has_texture,
        _ => {
            if use_rotation {
                pd.flag & (PFIELD_DO_LOCATION | PFIELD_DO_ROTATION) != 0
            } else {
                pd.flag & PFIELD_DO_LOCATION != 0
            }
        }
    }
}

fn is_effector_nonzero_strength(pd: &PartDeflect) -> bool {
    if pd.f_strength != 0.0 {
        return true;
    }
    if pd.forcefield == PFIELD_TEXTURE {
        return false;
    }
    if pd.f_noise > 0.0 || pd.f_flow != 0.0 {
        return true;
    }
    match pd.forcefield {
        PFIELD_BOID | PFIELD_GUIDE => true,
        PFIELD_VORTEX => pd.shape != PFIELD_SHAPE_POINT,
        PFIELD_DRAG => pd.f_damp != 0.0,
        _ => false,
    }
}

pub fn is_effector_relevant(
    pd: &PartDeflect,
    weights: &EffectorWeights,
    use_rotation: bool,
) -> bool {
    let weight = weights
        .weight
        .get(pd.forcefield as usize)
        .copied()
        .unwrap_or(0.0);
    weight != 0.0 && is_effector_enabled(pd, use_rotation) && is_effector_nonzero_strength(pd)
}

/// Caller-supplied effector source object.
#[derive(Clone, Debug, PartialEq)]
pub struct EffectorObject {
    pub name: String,
    pub pd: Option<PartDeflect>,
    /// Particle-system effector (`pd`/`pd2` already chosen).
    pub is_particle_system: bool,
    pub self_effect: bool,
    pub has_evaluated_mesh: bool,
    pub location: Float3,
    /// Effector normal (object Z axis).
    pub normal: Float3,
    /// Surface triangles / points for surface & points shapes.
    pub surface_tris: Vec<[Float3; 3]>,
    pub surface_velocities: Vec<Float3>,
    pub points: Vec<Float3>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct EffectorRelation {
    pub object_index: usize,
    pub is_particle_system: bool,
}

/// Relations for every object carrying a force field (object or
/// particle system), in list order.
pub fn bke_effector_relations_create(objects: &[EffectorObject]) -> Vec<EffectorRelation> {
    objects
        .iter()
        .enumerate()
        .filter(|(_, ob)| ob.pd.is_some())
        .map(|(object_index, ob)| EffectorRelation {
            object_index,
            is_particle_system: ob.is_particle_system,
        })
        .collect()
}

/// One evaluated effector ready to apply.
#[derive(Clone, Debug, PartialEq)]
pub struct EffectorCache {
    pub pd: PartDeflect,
    pub location: Float3,
    pub normal: Float3,
    pub surface_tris: Vec<[Float3; 3]>,
    pub surface_velocities: Vec<Float3>,
    pub points: Vec<Float3>,
    pub rng_state: u32,
}

/// Build the effector list: skips the source object itself,
/// irrelevant fields, self particle systems without self-effect,
/// and points-shape fields without a mesh.
pub fn bke_effectors_create(
    objects: &[EffectorObject],
    relations: &[EffectorRelation],
    source_index: Option<usize>,
    weights: &EffectorWeights,
    use_rotation: bool,
) -> Vec<EffectorCache> {
    let mut effectors = Vec::new();
    for relation in relations {
        let ob = &objects[relation.object_index];
        let Some(pd) = &ob.pd else { continue };
        if relation.is_particle_system {
            if source_index == Some(relation.object_index) && !ob.self_effect {
                continue;
            }
        } else if source_index == Some(relation.object_index) {
            continue;
        }
        if !is_effector_relevant(pd, weights, use_rotation) {
            continue;
        }
        if pd.shape == PFIELD_SHAPE_POINTS && !ob.has_evaluated_mesh {
            continue;
        }
        effectors.push(EffectorCache {
            pd: pd.clone(),
            location: ob.location,
            normal: normalize(ob.normal),
            surface_tris: ob.surface_tris.clone(),
            surface_velocities: ob.surface_velocities.clone(),
            points: ob.points.clone(),
            rng_state: pd.seed.wrapping_add(1),
        });
    }
    effectors
}

/* ------------------------------------------------------------------ */
/* Points                                                              */

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EffectedPoint {
    pub loc: Float3,
    pub vel: Float3,
    /// Angular velocity.
    pub ave: Float3,
    /// Rotation quaternion `[w, x, y, z]`.
    pub rot: [f32; 4],
    pub charge: f32,
    pub index: i32,
    /// `1 / dt` scaling used by upstream force accumulation.
    pub vel_to_sec: f32,
}

impl Default for EffectedPoint {
    fn default() -> Self {
        Self {
            loc: [0.0; 3],
            vel: [0.0; 3],
            ave: [0.0; 3],
            rot: [1.0, 0.0, 0.0, 0.0],
            charge: 0.0,
            index: 0,
            vel_to_sec: 1.0,
        }
    }
}

pub fn pd_point_from_loc(loc: Float3, vel: Float3, index: i32) -> EffectedPoint {
    EffectedPoint { loc, vel, index, ..Default::default() }
}

pub fn pd_point_from_soft(loc: Float3, vel: Float3, index: i32) -> EffectedPoint {
    pd_point_from_loc(loc, vel, index)
}

pub fn pd_point_from_particle(
    loc: Float3,
    vel: Float3,
    ave: Float3,
    rot: [f32; 4],
    charge: f32,
    index: i32,
) -> EffectedPoint {
    EffectedPoint {
        loc,
        vel,
        ave,
        rot,
        charge,
        index,
        vel_to_sec: 1.0,
    }
}

/* ------------------------------------------------------------------ */
/* Falloff                                                             */

fn falloff_func(fac: f32, use_min: bool, mindist: f32, use_max: bool, maxdist: f32, power: f32) -> f32 {
    if use_max && fac > maxdist {
        return 0.0;
    }
    if use_min && fac < mindist {
        return 1.0;
    }
    let mindist = if use_min { mindist } else { 0.0 };
    (1.0 + fac - mindist).powf(-power)
}

fn falloff_func_dist(pd: &PartDeflect, fac: f32) -> f32 {
    falloff_func(
        fac,
        pd.flag & PFIELD_USEMIN != 0,
        pd.mindist,
        pd.flag & PFIELD_USEMAX != 0,
        pd.maxdist,
        pd.f_power,
    )
}

fn falloff_func_rad(pd: &PartDeflect, fac: f32) -> f32 {
    falloff_func(
        fac,
        pd.flag & PFIELD_USEMINR != 0,
        pd.minrad,
        pd.flag & PFIELD_USEMAXR != 0,
        pd.maxrad,
        pd.f_power_r,
    )
}

/// Per-point effector geometry (`EffectorData`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct EffectorData {
    /// Vector from effector to point.
    pub vec_to_point: Float3,
    pub vec_to_point2: Float3,
    pub nor: Float3,
    pub nor2: Float3,
    pub distance: f32,
    pub falloff: f32,
    pub surface_vel: Float3,
}

pub fn effector_falloff(
    eff: &EffectorCache,
    efd: &EffectorData,
    weights: Option<&EffectorWeights>,
) -> f32 {
    let pd = &eff.pd;
    let mut falloff = match weights {
        Some(weights) => {
            weights.weight[0]
                * weights
                    .weight
                    .get(pd.forcefield as usize)
                    .copied()
                    .unwrap_or(0.0)
        }
        None => 1.0,
    };
    let fac = dot(efd.nor, efd.vec_to_point2);
    if (pd.zdir == PFIELD_Z_POS && fac < 0.0) || (pd.zdir == PFIELD_Z_NEG && fac > 0.0) {
        return 0.0;
    }
    match pd.falloff {
        PFIELD_FALL_SPHERE => falloff *= falloff_func_dist(pd, efd.distance),
        PFIELD_FALL_TUBE => {
            falloff *= falloff_func_dist(pd, fac.abs());
            if falloff == 0.0 {
                return 0.0;
            }
            let radial = sub(efd.vec_to_point2, scale(efd.nor, fac));
            falloff *= falloff_func_rad(pd, length(radial));
        }
        PFIELD_FALL_CONE => {
            falloff *= falloff_func_dist(pd, fac.abs());
            if falloff == 0.0 {
                return 0.0;
            }
            let len = length(efd.vec_to_point2);
            let angle_deg = if len > 0.0 {
                (fac / len).clamp(-1.0, 1.0).acos().to_degrees()
            } else {
                0.0
            };
            falloff *= falloff_func_rad(pd, angle_deg);
        }
        _ => {}
    }
    falloff
}

/* ------------------------------------------------------------------ */
/* Visibility / closest surface                                        */

fn ray_tri(origin: Float3, dir: Float3, tri: [Float3; 3]) -> Option<f32> {
    let e1 = sub(tri[1], tri[0]);
    let e2 = sub(tri[2], tri[0]);
    let p = cross(dir, e2);
    let det = dot(e1, p);
    if det.abs() < 1e-12 {
        return None;
    }
    let inv = 1.0 / det;
    let t = sub(origin, tri[0]);
    let u = dot(t, p) * inv;
    if !(0.0..=1.0).contains(&u) {
        return None;
    }
    let q = cross(t, e1);
    let v = dot(dir, q) * inv;
    if v < 0.0 || u + v > 1.0 {
        return None;
    }
    let dist = dot(e2, q) * inv;
    if dist > 0.0 {
        Some(dist)
    } else {
        None
    }
}

/// Visibility factor: 0 when a collider triangle blocks the segment
/// from the effector to the point, else 1 (upstream ray-casts the
/// collider BVHs; here supplied triangles).
pub fn eff_calc_visibility(
    colliders: &[[Float3; 3]],
    effector_loc: Float3,
    point_loc: Float3,
) -> f32 {
    let to_point = sub(point_loc, effector_loc);
    let dist = length(to_point);
    if dist == 0.0 {
        return 1.0;
    }
    let dir = scale(to_point, 1.0 / dist);
    for tri in colliders {
        if let Some(hit) = ray_tri(effector_loc, dir, *tri) {
            if hit < dist {
                return 0.0;
            }
        }
    }
    1.0
}

fn closest_point_tri(p: Float3, tri: [Float3; 3]) -> Float3 {
    let (a, b, c) = (tri[0], tri[1], tri[2]);
    let ab = sub(b, a);
    let ac = sub(c, a);
    let ap = sub(p, a);
    let d1 = dot(ab, ap);
    let d2 = dot(ac, ap);
    if d1 <= 0.0 && d2 <= 0.0 {
        return a;
    }
    let bp = sub(p, b);
    let d3 = dot(ab, bp);
    let d4 = dot(ac, bp);
    if d3 >= 0.0 && d4 <= d3 {
        return b;
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        return add(a, scale(ab, d1 / (d1 - d3)));
    }
    let cp = sub(p, c);
    let d5 = dot(ab, cp);
    let d6 = dot(ac, cp);
    if d6 >= 0.0 && d5 <= d6 {
        return c;
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        return add(a, scale(ac, d2 / (d2 - d6)));
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && (d4 - d3) >= 0.0 && (d5 - d6) >= 0.0 {
        let w = (d4 - d3) / ((d4 - d3) + (d5 - d6));
        return add(b, scale(sub(c, b), w));
    }
    let denom = 1.0 / (va + vb + vc);
    add(a, add(scale(ab, vb * denom), scale(ac, vc * denom)))
}

/// Closest point on the supplied surface triangles, with face normal
/// and averaged vertex velocity when provided.
pub fn closest_point_on_surface(
    tris: &[[Float3; 3]],
    velocities: &[Float3],
    co: Float3,
) -> Option<(Float3, Float3, Float3)> {
    let mut best: Option<(f32, usize, Float3)> = None;
    for (i, tri) in tris.iter().enumerate() {
        let closest = closest_point_tri(co, *tri);
        let dist_sq = dot(sub(co, closest), sub(co, closest));
        if best.map_or(true, |(best_sq, _, _)| dist_sq < best_sq) {
            best = Some((dist_sq, i, closest));
        }
    }
    let (_, index, closest) = best?;
    let tri = tris[index];
    let normal = normalize(cross(sub(tri[1], tri[0]), sub(tri[2], tri[0])));
    let velocity = if velocities.len() >= (index + 1) * 3 {
        let sum = add(
            add(velocities[index * 3], velocities[index * 3 + 1]),
            velocities[index * 3 + 2],
        );
        scale(sum, 1.0 / 3.0)
    } else {
        [0.0; 3]
    };
    Some((closest, normal, velocity))
}

/* ------------------------------------------------------------------ */
/* Effector data / forces                                              */

/// Fill `EffectorData` for a point according to the field shape.
/// Returns false when the field cannot affect the point (e.g. no
/// surface). `colliders` are used only with `PFIELD_VISIBILITY`.
pub fn get_effector_data(
    eff: &EffectorCache,
    point: &EffectedPoint,
    weights: Option<&EffectorWeights>,
    colliders: &[[Float3; 3]],
) -> Option<EffectorData> {
    let pd = &eff.pd;
    let mut efd = EffectorData {
        nor: eff.normal,
        nor2: eff.normal,
        ..Default::default()
    };
    match pd.shape {
        PFIELD_SHAPE_SURFACE => {
            let (surface_co, surface_nor, surface_vel) =
                closest_point_on_surface(&eff.surface_tris, &eff.surface_velocities, point.loc)?;
            efd.vec_to_point = sub(point.loc, surface_co);
            efd.vec_to_point2 = efd.vec_to_point;
            efd.nor = surface_nor;
            efd.nor2 = surface_nor;
            efd.surface_vel = surface_vel;
        }
        PFIELD_SHAPE_POINTS => {
            // Nearest supplied point.
            let nearest = eff.points.iter().min_by(|a, b| {
                let da = dot(sub(point.loc, **a), sub(point.loc, **a));
                let db = dot(sub(point.loc, **b), sub(point.loc, **b));
                da.partial_cmp(&db).unwrap_or(std::cmp::Ordering::Equal)
            })?;
            efd.vec_to_point = sub(point.loc, *nearest);
            efd.vec_to_point2 = efd.vec_to_point;
        }
        PFIELD_SHAPE_PLANE => {
            efd.vec_to_point = sub(point.loc, eff.location);
            // Projected distance along the normal drives falloff.
            efd.vec_to_point2 = efd.vec_to_point;
        }
        _ => {
            // Point (and line, treated as its origin here).
            efd.vec_to_point = sub(point.loc, eff.location);
            efd.vec_to_point2 = efd.vec_to_point;
        }
    }
    efd.distance = length(efd.vec_to_point);
    efd.falloff = effector_falloff(eff, &efd, weights);
    if pd.flag & PFIELD_VISIBILITY != 0 && efd.falloff != 0.0 {
        efd.falloff *= eff_calc_visibility(colliders, eff.location, point.loc);
    }
    Some(efd)
}

fn next_random(state: &mut u32) -> f32 {
    // xorshift32; upstream uses BLI RNG seeded per effector.
    let mut x = if *state == 0 { 0x9E37_79B9 } else { *state };
    x ^= x << 13;
    x ^= x >> 17;
    x ^= x << 5;
    *state = x;
    (x as f32) / (u32::MAX as f32)
}

/// Randomized wind strength jitter (`wind_func`).
fn wind_func(state: &mut u32, strength: f32) -> f32 {
    let random = ((next_random(state) * 2357.0) as i32 + 1) % 128;
    let force = next_random(state) + 1.0;
    let sign = if random as f32 > 64.0 { 1.0 } else { -1.0 };
    sign * (random as f32 / force) * strength / 128.0
}

fn noise_3d(p: Float3, seed: f32) -> f32 {
    let hash = |n: [i32; 3]| -> f32 {
        let mut h = (n[0] as u32).wrapping_mul(0x8DA6_B343)
            ^ (n[1] as u32).wrapping_mul(0xD816_3841)
            ^ (n[2] as u32).wrapping_mul(0xCB1A_B31F)
            ^ (seed as u32).wrapping_mul(0x9E37_79B1);
        h ^= h >> 13;
        h = h.wrapping_mul(0x85EB_CA6B);
        h ^= h >> 16;
        h as f32 / u32::MAX as f32
    };
    let cell = [p[0].floor(), p[1].floor(), p[2].floor()];
    let frac = [p[0] - cell[0], p[1] - cell[1], p[2] - cell[2]];
    let smooth = [
        frac[0] * frac[0] * (3.0 - 2.0 * frac[0]),
        frac[1] * frac[1] * (3.0 - 2.0 * frac[1]),
        frac[2] * frac[2] * (3.0 - 2.0 * frac[2]),
    ];
    let mut result = 0.0;
    for dx in 0..2 {
        for dy in 0..2 {
            for dz in 0..2 {
                let weight = (if dx == 0 { 1.0 - smooth[0] } else { smooth[0] })
                    * (if dy == 0 { 1.0 - smooth[1] } else { smooth[1] })
                    * (if dz == 0 { 1.0 - smooth[2] } else { smooth[2] });
                result += weight
                    * hash([
                        cell[0] as i32 + dx,
                        cell[1] as i32 + dy,
                        cell[2] as i32 + dz,
                    ]);
            }
        }
    }
    result
}

/// Caller-supplied samples for texture/fluid fields.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct EffectorSamples {
    /// Texture RGB (or gradient/curl vector) at the point.
    pub texture_value: Float3,
    /// Fluid velocity at the point and its density.
    pub fluid_velocity: Float3,
    pub fluid_density: f32,
}

/// Force from one physical effector on a point. Guide/boid fields
/// contribute nothing here (handled by their own systems upstream).
pub fn do_physical_effector(
    eff: &mut EffectorCache,
    efd: &EffectorData,
    point: &EffectedPoint,
    samples: &EffectorSamples,
) -> Float3 {
    let pd = &eff.pd;
    let mut strength = pd.f_strength;
    if pd.f_noise > 0.0 {
        strength += wind_func(&mut eff.rng_state, pd.f_noise);
    }
    let falloff = efd.falloff;
    let to_point = efd.vec_to_point;
    let dir = normalize(to_point);
    match pd.forcefield {
        PFIELD_WIND => {
            // Along the normal, scaled by how perpendicular the
            // point velocity / surface is (wind factor).
            let mut force = scale(efd.nor, strength * falloff);
            if pd.f_wind_factor != 0.0 {
                let facing = dot(normalize(point.vel), efd.nor).abs();
                force = scale(force, 1.0 - pd.f_wind_factor * facing);
            }
            force
        }
        PFIELD_FORCE => {
            if pd.flag & PFIELD_GRAVITATION != 0 {
                if efd.distance == 0.0 {
                    return [0.0; 3];
                }
                strength /= efd.distance * efd.distance;
            }
            // Negative strength attracts (toward the effector).
            scale(dir, -strength * falloff)
        }
        PFIELD_VORTEX => {
            if pd.shape == PFIELD_SHAPE_POINT {
                let force = normalize(cross(efd.nor, to_point));
                scale(force, strength * efd.distance * falloff)
            } else {
                // Inward pull toward the axis plus tangential swirl.
                let tangent = cross(efd.nor2, efd.vec_to_point2);
                let inward = cross(efd.nor2, scale(tangent, strength * falloff));
                scale(inward, falloff)
            }
        }
        PFIELD_MAGNET => {
            let field = scale(normalize(cross(efd.nor, to_point)), strength * falloff);
            scale(cross(point.vel, field), point.vel_to_sec)
        }
        PFIELD_HARMONIC => {
            let mut force = scale(to_point, -strength * falloff);
            let damp = pd.f_damp;
            let damping = scale(
                point.vel,
                -damp * 2.0 * strength.abs().sqrt() * point.vel_to_sec,
            );
            force = add(force, damping);
            force
        }
        PFIELD_CHARGE => scale(dir, -point.charge * strength * falloff),
        PFIELD_LENNARDJ => {
            // Lennard-Jones: strong repulsion close, weak attraction far.
            if efd.distance == 0.0 {
                return [0.0; 3];
            }
            let ratio = pd.f_size.max(0.001) / efd.distance;
            let fac = falloff * (ratio.powi(13) - ratio.powi(7));
            scale(dir, strength * fac)
        }
        PFIELD_TURBULENCE => {
            let size = if pd.f_size == 0.0 { 1.0 } else { pd.f_size };
            let p = scale(point.loc, 1.0 / size);
            let force = [
                -1.0 + 2.0 * noise_3d(p, pd.seed as f32),
                -1.0 + 2.0 * noise_3d(add(p, [31.4, 0.0, 0.0]), pd.seed as f32),
                -1.0 + 2.0 * noise_3d(add(p, [0.0, 47.9, 0.0]), pd.seed as f32),
            ];
            scale(force, strength * falloff)
        }
        PFIELD_DRAG => {
            let speed = length(point.vel) * point.vel_to_sec;
            let capped = strength.min(2.0);
            scale(
                normalize(point.vel),
                -falloff * speed * (capped * speed + pd.f_damp),
            )
        }
        PFIELD_FLUIDFLOW => {
            let influence = strength * falloff * samples.fluid_density.max(0.0);
            scale(samples.fluid_velocity, influence)
        }
        PFIELD_TEXTURE => do_texture_effector(eff, efd, point, samples),
        _ => [0.0; 3],
    }
}

/// Texture field: RGB mode maps colour to force axes, gradient/curl
/// use the supplied vector directly; scaled by strength/falloff.
pub fn do_texture_effector(
    eff: &EffectorCache,
    efd: &EffectorData,
    _point: &EffectedPoint,
    samples: &EffectorSamples,
) -> Float3 {
    let pd = &eff.pd;
    let value = match pd.tex_mode {
        PFIELD_TEX_RGB => [
            samples.texture_value[0] - 0.5,
            samples.texture_value[1] - 0.5,
            samples.texture_value[2] - 0.5,
        ],
        _ => samples.texture_value,
    };
    scale(value, pd.f_strength * efd.falloff)
}

/// Apply all effectors to a point: total force plus flow damping of
/// velocity/angular velocity. Returns `(force, ave_delta)`.
pub fn bke_effectors_apply(
    effectors: &mut [EffectorCache],
    point: &EffectedPoint,
    weights: Option<&EffectorWeights>,
    colliders: &[[Float3; 3]],
    samples: &EffectorSamples,
) -> (Float3, Float3) {
    let mut total_force = [0.0f32; 3];
    let mut ave_delta = [0.0f32; 3];
    for eff in effectors.iter_mut() {
        let Some(efd) = get_effector_data(eff, point, weights, colliders) else {
            continue;
        };
        if efd.falloff == 0.0 {
            continue;
        }
        let force = do_physical_effector(eff, &efd, point, samples);
        let inv = if point.vel_to_sec != 0.0 {
            1.0 / point.vel_to_sec
        } else {
            1.0
        };
        total_force = add(total_force, scale(force, inv));
        // Flow: drag velocity toward the field flow.
        if eff.pd.f_flow != 0.0 {
            total_force = add(
                total_force,
                scale(point.vel, -eff.pd.f_flow * efd.falloff),
            );
            ave_delta = add(
                ave_delta,
                scale(point.ave, -eff.pd.f_flow * efd.falloff),
            );
        }
    }
    (total_force, ave_delta)
}

/* ------------------------------------------------------------------ */
/* Simulation debug data                                               */

pub fn bke_sim_debug_data_hash(i: i32) -> u32 {
    // Upstream integer hash (Knuth multiplicative).
    (i as u32).wrapping_mul(2654435761)
}

pub fn bke_sim_debug_data_hash_combine(kx: u32, ky: u32) -> u32 {
    kx ^ ky.wrapping_add(0x9E37_79B9).wrapping_add(kx << 6).wrapping_add(kx >> 2)
}

#[derive(Clone, Debug, PartialEq)]
pub struct SimDebugElement {
    pub type_: i32,
    pub category: String,
    pub loc: Float3,
    pub vec: Float3,
    pub color: [f32; 4],
}

#[derive(Clone, Debug, Default)]
pub struct SimDebugData {
    pub enabled: bool,
    pub elements: HashMap<u32, SimDebugElement>,
}

impl SimDebugData {
    pub fn set_enabled(&mut self, enable: bool) {
        self.enabled = enable;
        if !enable {
            self.elements.clear();
        }
    }
    pub fn add_element(&mut self, hash: u32, element: SimDebugElement) {
        if !self.enabled {
            self.enabled = true;
        }
        self.elements.insert(hash, element);
    }
    pub fn remove_element(&mut self, hash: u32) {
        self.elements.remove(&hash);
    }
    pub fn clear(&mut self) {
        self.elements.clear();
    }
    pub fn clear_category(&mut self, category: &str) {
        self.elements.retain(|_, e| e.category != category);
    }
}

/* ------------------------------------------------------------------ */
/* Vector helpers                                                      */

fn sub(a: Float3, b: Float3) -> Float3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn add(a: Float3, b: Float3) -> Float3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn scale(a: Float3, s: f32) -> Float3 {
    [a[0] * s, a[1] * s, a[2] * s]
}
fn dot(a: Float3, b: Float3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: Float3, b: Float3) -> Float3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn length(a: Float3) -> f32 {
    dot(a, a).sqrt()
}
fn normalize(a: Float3) -> Float3 {
    let len = length(a);
    if len > 0.0 {
        scale(a, 1.0 / len)
    } else {
        [0.0; 3]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn object(name: &str, pd: PartDeflect) -> EffectorObject {
        EffectorObject {
            name: name.to_string(),
            pd: Some(pd),
            is_particle_system: false,
            self_effect: false,
            has_evaluated_mesh: true,
            location: [0.0; 3],
            normal: [0.0, 0.0, 1.0],
            surface_tris: Vec::new(),
            surface_velocities: Vec::new(),
            points: Vec::new(),
        }
    }

    #[test]
    fn defaults_and_relevance() {
        let wind = bke_partdeflect_new(PFIELD_WIND, 10);
        assert_eq!(wind.shape, PFIELD_SHAPE_PLANE);
        assert_eq!(wind.f_flow, 1.0);
        assert_eq!(wind.seed, 11);
        let weights = bke_effector_add_weights(None);
        assert!(is_effector_relevant(&wind, &weights, false));
        let mut zero = bke_partdeflect_new(PFIELD_FORCE, 0);
        zero.f_strength = 0.0;
        assert!(!is_effector_relevant(&zero, &weights, false));
        let mut texture = bke_partdeflect_new(PFIELD_TEXTURE, 0);
        assert!(!is_effector_relevant(&texture, &weights, false));
        texture.has_texture = true;
        assert!(is_effector_relevant(&texture, &weights, false));
    }

    #[test]
    fn effectors_skip_source_and_irrelevant() {
        let objects = vec![
            object("source", bke_partdeflect_new(PFIELD_FORCE, 0)),
            object("wind", bke_partdeflect_new(PFIELD_WIND, 0)),
        ];
        let relations = bke_effector_relations_create(&objects);
        let weights = bke_effector_add_weights(None);
        let effectors = bke_effectors_create(&objects, &relations, Some(0), &weights, false);
        assert_eq!(effectors.len(), 1);
        assert_eq!(effectors[0].pd.forcefield, PFIELD_WIND);
    }

    #[test]
    fn falloff_sphere_and_maxdist() {
        let mut pd = bke_partdeflect_new(PFIELD_FORCE, 0);
        pd.f_power = 2.0;
        let eff = EffectorCache {
            pd: pd.clone(),
            location: [0.0; 3],
            normal: [0.0, 0.0, 1.0],
            surface_tris: Vec::new(),
            surface_velocities: Vec::new(),
            points: Vec::new(),
            rng_state: 1,
        };
        let efd = EffectorData {
            vec_to_point: [3.0, 0.0, 0.0],
            vec_to_point2: [3.0, 0.0, 0.0],
            nor: [0.0, 0.0, 1.0],
            nor2: [0.0, 0.0, 1.0],
            distance: 3.0,
            falloff: 0.0,
            surface_vel: [0.0; 3],
        };
        // (1 + 3)^-2 = 1/16.
        assert!((effector_falloff(&eff, &efd, None) - 0.0625).abs() < 1e-6);
        let mut eff = eff;
        eff.pd.flag |= PFIELD_USEMAX;
        eff.pd.maxdist = 2.0;
        assert_eq!(effector_falloff(&eff, &efd, None), 0.0);
    }

    #[test]
    fn force_attracts_and_wind_pushes() {
        let weights = bke_effector_add_weights(None);
        let objects = vec![object("force", bke_partdeflect_new(PFIELD_FORCE, 0))];
        let relations = bke_effector_relations_create(&objects);
        let mut effectors = bke_effectors_create(&objects, &relations, None, &weights, false);
        let point = pd_point_from_loc([1.0, 0.0, 0.0], [0.0; 3], 0);
        let (force, _) =
            bke_effectors_apply(&mut effectors, &point, Some(&weights), &[], &Default::default());
        assert!(force[0] < 0.0, "positive strength attracts: {force:?}");

        let objects = vec![object("wind", bke_partdeflect_new(PFIELD_WIND, 0))];
        let relations = bke_effector_relations_create(&objects);
        let mut effectors = bke_effectors_create(&objects, &relations, None, &weights, false);
        let (force, _) =
            bke_effectors_apply(&mut effectors, &point, Some(&weights), &[], &Default::default());
        assert!(force[2] > 0.0, "wind pushes along +Z: {force:?}");
    }

    #[test]
    fn visibility_blocked() {
        let wall = [[[ -1.0, -1.0, 0.5], [1.0, -1.0, 0.5], [0.0, 1.0, 0.5]]];
        assert_eq!(eff_calc_visibility(&wall, [0.0, 0.0, 0.0], [0.0, 0.0, 1.0]), 0.0);
        assert_eq!(eff_calc_visibility(&wall, [0.0, 0.0, 0.0], [5.0, 0.0, 1.0]), 1.0);
    }

    #[test]
    fn debug_data_store() {
        let mut data = SimDebugData::default();
        let hash = bke_sim_debug_data_hash_combine(bke_sim_debug_data_hash(1), 2);
        data.add_element(
            hash,
            SimDebugElement {
                type_: 0,
                category: "test".to_string(),
                loc: [0.0; 3],
                vec: [1.0, 0.0, 0.0],
                color: [1.0; 4],
            },
        );
        assert!(data.enabled);
        assert_eq!(data.elements.len(), 1);
        data.clear_category("test");
        assert!(data.elements.is_empty());
    }
}

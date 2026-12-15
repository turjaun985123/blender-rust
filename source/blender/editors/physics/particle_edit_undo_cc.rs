//! Rust port of `source/blender/editors/physics/particle_edit_undo.cc` (stand-in types, no copied C++).
pub const ORIGINAL_PATH: &str = "source/blender/editors/physics/particle_edit_undo.cc";
pub const ORIGINAL_LINES: u32 = 308;
pub const STATUS: &str = "written";

pub const UNDO_IDENTIFIER: &str = "EDIT_PARTICLE";
pub const LOG_CHANNEL: &str = "undo.particle";
#[derive(Clone, Debug, Default, PartialEq)]
pub struct HairKey { pub co: [f32; 3], pub time: f32 }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EditKey { pub co: [f32; 3], pub vel: [f32; 3], pub rot: [f32; 4],
    pub ftime: f32, pub flag: u32 }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EditPoint { pub keys: Vec<EditKey>, pub flag: u32 }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MemCacheFrame { pub frame: i32, pub locations: Vec<[f32;3]>,
    pub velocities: Vec<[f32;3]>, pub rotations: Vec<[f32;4]> }
/// Live edit cache (hair particles or point-cache memory, as upstream).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PtCacheEdit { pub points: Vec<EditPoint>, pub particles: Option<Vec<Vec<HairKey>>>,
    pub psys_flag: u32, pub mem_cache: Vec<MemCacheFrame>, pub mirror_cache_present: bool }
impl PtCacheEdit { pub fn totpoint(&self) -> usize { self.points.len() } }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PtCacheUndo { pub points: Vec<EditPoint>, pub particles: Option<Vec<Vec<HairKey>>>,
    pub psys_flag: u32, pub mem_cache: Vec<MemCacheFrame>, pub undo_size: usize }
impl PtCacheUndo { pub fn totpoint(&self) -> usize { self.points.len() } }
fn estimate_size(u: &PtCacheUndo) -> usize {
    let keys: usize = u.points.iter().map(|p| p.keys.len()).sum();
    let hair: usize = u.particles.as_ref().map_or(0, |ps| ps.iter().map(|h| h.len()).sum());
    64 + u.points.len() * 32 + keys * 48 + hair * 16 }
/// Deep-copy edit cache into the undo snapshot.
pub fn undoptcache_from_editcache(edit: &PtCacheEdit) -> PtCacheUndo {
    let mut undo = PtCacheUndo { points: edit.points.clone(),
        particles: edit.particles.clone(), psys_flag: edit.psys_flag,
        mem_cache: if edit.particles.is_none() { edit.mem_cache.clone() } else { Vec::new() },
        undo_size: 0 };
    undo.undo_size = estimate_size(&undo); undo }
/// Restore snapshot; key coords/times are re-linked to hair or mem-cache data.
pub fn undoptcache_to_editcache(undo: &PtCacheUndo, edit: &mut PtCacheEdit) {
    edit.mirror_cache_present = false;
    edit.points = undo.points.clone();
    if let Some(particles) = &undo.particles {
        edit.particles = Some(particles.clone());
        edit.psys_flag = undo.psys_flag;
        for (point, hair) in edit.points.iter_mut().zip(particles) {
            for (key, hkey) in point.keys.iter_mut().zip(hair) {
                key.co = hkey.co; key.ftime = hkey.time; } }
    } else {
        edit.mem_cache = undo.mem_cache.clone();
        for frame in &undo.mem_cache {
            for (p, point) in edit.points.iter_mut().enumerate() {
                for key in &mut point.keys {
                    if key.ftime as i32 == frame.frame {
                        if let Some(v) = frame.locations.get(p) { key.co = *v; }
                        if let Some(v) = frame.velocities.get(p) { key.vel = *v; }
                        if let Some(v) = frame.rotations.get(p) { key.rot = *v; } } } } }
    } }
pub fn undoptcache_free_data(undo: &mut PtCacheUndo) {
    undo.points.clear(); undo.particles = None; undo.mem_cache.clear(); undo.undo_size = 0; }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ParticleUndoStep { pub scene_id: u64, pub object_id: u64,
    pub undo: Option<PtCacheUndo> }
pub fn particle_undosys_poll(in_particle_edit_mode: bool) -> bool { in_particle_edit_mode }
pub fn particle_undosys_step_encode(scene_id: u64, object_id: u64, edit: &PtCacheEdit)
        -> ParticleUndoStep {
    ParticleUndoStep { scene_id, object_id, undo: Some(undoptcache_from_editcache(edit)) } }
pub fn particle_undosys_step_decode(step: &ParticleUndoStep, edit: &mut PtCacheEdit) -> bool {
    match &step.undo { Some(u) => { undoptcache_to_editcache(u, edit); true } None => false } }
pub fn particle_undosys_step_free(step: &mut ParticleUndoStep) {
    if let Some(u) = &mut step.undo { undoptcache_free_data(u); } step.undo = None; }
pub fn particle_undosys_foreach_id_ref(step: &ParticleUndoStep) -> Vec<u64> {
    vec![step.scene_id, step.object_id] }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UndoTypeDef { pub identifier: &'static str, pub poll: &'static str }
pub fn ed_particle_undosys_type() -> UndoTypeDef {
    UndoTypeDef { identifier: UNDO_IDENTIFIER, poll: "particle_undosys_poll" } }
#[cfg(test)] mod tests { use super::*;
    #[test] fn hair_roundtrip() { let mut edit = PtCacheEdit {
        points: vec![EditPoint { keys: vec![EditKey::default()], flag: 0 }],
        particles: Some(vec![vec![HairKey { co: [1.0,2.0,3.0], time: 0.5 }]]),
        psys_flag: 7, ..Default::default() };
        let step = particle_undosys_step_encode(1, 2, &edit);
        edit.points[0].keys[0].co = [9.0;3];
        assert!(particle_undosys_step_decode(&step, &mut edit));
        assert_eq!(edit.points[0].keys[0].co, [1.0,2.0,3.0]);
        assert_eq!(edit.psys_flag, 7); } }

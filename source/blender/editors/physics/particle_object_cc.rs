//! Rust port of `source/blender/editors/physics/particle_object.cc` (stand-in types, no copied C++).
pub const ORIGINAL_PATH: &str = "source/blender/editors/physics/particle_object.cc";
pub const ORIGINAL_LINES: u32 = 1462;
pub const STATUS: &str = "written-partial: DNA/RNA/depsgraph, hair emitter remapping and mesh interpolation over stand-ins";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperatorDef { pub idname: &'static str, pub name: &'static str,
    pub description: &'static str, pub poll: &'static str,
    pub flags: &'static [&'static str], pub props: &'static [&'static str] }
const REG_UNDO: &[&str] = &["OPTYPE_REGISTER", "OPTYPE_UNDO"];

pub const OPERATORS: &[OperatorDef] = &[
    OperatorDef { idname: "OBJECT_OT_particle_system_add", name: "Add Particle System Slot", description: "Add a particle system",
        poll: "psys_poll", flags: REG_UNDO, props: &[] },
    OperatorDef { idname: "OBJECT_OT_particle_system_remove", name: "Remove Particle System Slot", description: "Remove the selected particle system",
        poll: "psys_poll", flags: REG_UNDO, props: &[] },
    OperatorDef { idname: "PARTICLE_OT_new", name: "New Particle Settings", description: "Add new particle settings",
        poll: "psys_poll", flags: REG_UNDO, props: &[] },
    OperatorDef { idname: "PARTICLE_OT_new_target", name: "New Particle Target", description: "Add a new particle target",
        poll: "psys_poll", flags: REG_UNDO, props: &[] },
    OperatorDef { idname: "PARTICLE_OT_target_remove", name: "Remove Particle Target", description: "Remove the selected particle target",
        poll: "psys_poll", flags: REG_UNDO, props: &[] },
    OperatorDef { idname: "PARTICLE_OT_target_move_up", name: "Move Up Target", description: "Move particle target up in the list",
        poll: "psys_poll", flags: REG_UNDO, props: &[] },
    OperatorDef { idname: "PARTICLE_OT_target_move_down", name: "Move Down Target", description: "Move particle target down in the list",
        poll: "psys_poll", flags: REG_UNDO, props: &[] },
    OperatorDef { idname: "PARTICLE_OT_dupliob_refresh", name: "Refresh Instance Objects", description: "Refresh list of instance objects and their weights",
        poll: "psys_poll", flags: REG_UNDO, props: &[] },
    OperatorDef { idname: "PARTICLE_OT_dupliob_move_up", name: "Move Up Instance Object", description: "Move instance object up in the list",
        poll: "psys_poll", flags: REG_UNDO, props: &[] },
    OperatorDef { idname: "PARTICLE_OT_dupliob_copy", name: "Copy Particle Instance Object", description: "Duplicate the current instance object",
        poll: "psys_poll", flags: REG_UNDO, props: &[] },
    OperatorDef { idname: "PARTICLE_OT_dupliob_remove", name: "Remove Particle Instance Object", description: "Remove the selected instance object",
        poll: "psys_poll", flags: REG_UNDO, props: &[] },
    OperatorDef { idname: "PARTICLE_OT_dupliob_move_down", name: "Move Down Instance Object", description: "Move instance object down in the list",
        poll: "psys_poll", flags: REG_UNDO, props: &[] },
    OperatorDef { idname: "PARTICLE_OT_disconnect_hair", name: "Disconnect Hair", description: "Disconnect hair from the emitter mesh",
        poll: "psys_poll", flags: &["OPTYPE_UNDO"], props: &["all=false"] },
    OperatorDef { idname: "PARTICLE_OT_connect_hair", name: "Connect Hair", description: "Connect hair to the emitter mesh",
        poll: "psys_poll", flags: &["OPTYPE_UNDO"], props: &["all=false"] },
    OperatorDef { idname: "PARTICLE_OT_copy_particle_systems", name: "Copy Particle Systems", description: "Copy particle systems from the active object to selected objects",
        poll: "psys_poll", flags: REG_UNDO, props: &["space=OBJECT","remove_target_particles=true","use_active"] },
    OperatorDef { idname: "PARTICLE_OT_duplicate_particle_system", name: "Duplicate Particle System", description: "Duplicate particle system within the active object",
        poll: "psys_poll", flags: REG_UNDO, props: &["use_duplicate_settings"] },
    OperatorDef { idname: "PARTICLE_OT_particle_system_remove_all", name: "Remove All Particle Systems", description: "Remove all particle system within the active object",
        poll: "psys_poll", flags: REG_UNDO, props: &[] },
];
#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum CopyParticlesSpace { Object, World }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ParticleTarget { pub object: String, pub time: f32 }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DupliObject { pub object: String, pub weight: f32 }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ParticleSettings { pub name: String, pub count: i32, pub hair: bool,
    pub targets: Vec<ParticleTarget>, pub active_target: usize,
    pub dupli_objects: Vec<DupliObject>, pub active_dupli: usize }
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ParticleSystemSlot { pub name: String, pub settings: ParticleSettings,
    pub hair_connected: bool, pub edited: bool }
#[derive(Clone, Debug, Default)]
pub struct ParticleObject { pub name: String, pub editable: bool, pub selected: bool,
    pub systems: Vec<ParticleSystemSlot>, pub active_system: usize }
impl ParticleObject {
    pub fn active_mut(&mut self) -> Option<&mut ParticleSystemSlot> {
        self.systems.get_mut(self.active_system) }
}
pub fn psys_poll(ob: Option<&ParticleObject>) -> bool {
    ob.is_some_and(|o| o.editable && !o.systems.is_empty()) }
pub fn particle_system_add_exec(ob: &mut ParticleObject) -> usize {
    let n = ob.systems.len() + 1;
    ob.systems.push(ParticleSystemSlot { name: format!("ParticleSystem.{n:03}"),
        settings: ParticleSettings { name: format!("ParticleSettings.{n:03}"), count: 1000,
            ..Default::default() }, hair_connected: true, edited: false });
    ob.active_system = ob.systems.len() - 1; ob.active_system }
pub fn particle_system_remove_exec(ob: &mut ParticleObject) -> bool {
    if ob.systems.is_empty() { return false; }
    ob.systems.remove(ob.active_system.min(ob.systems.len() - 1));
    if ob.active_system > 0 { ob.active_system -= 1; } true }
pub fn new_particle_settings_exec(ob: &mut ParticleObject) -> bool {
    let Some(slot) = ob.active_mut() else { return false };
    slot.settings = ParticleSettings { name: "ParticleSettings".into(), count: 1000, ..Default::default() };
    true }
fn move_item<T>(v: &mut Vec<T>, active: &mut usize, delta: i32) -> bool {
    if v.is_empty() { return false; }
    let from = (*active).min(v.len() - 1);
    let to = from as i32 + delta;
    if to < 0 || to as usize >= v.len() { return false; }
    v.swap(from, to as usize); *active = to as usize; true }
pub fn new_particle_target_exec(ob: &mut ParticleObject, target: &str) -> bool {
    let Some(s) = ob.active_mut() else { return false };
    s.settings.targets.push(ParticleTarget { object: target.into(), time: 0.0 });
    s.settings.active_target = s.settings.targets.len() - 1; true }
pub fn remove_particle_target_exec(ob: &mut ParticleObject) -> bool {
    let Some(s) = ob.active_mut() else { return false };
    if s.settings.targets.is_empty() { return false; }
    let i = s.settings.active_target.min(s.settings.targets.len() - 1);
    s.settings.targets.remove(i);
    if s.settings.active_target > 0 { s.settings.active_target -= 1; } true }
pub fn target_move_exec(ob: &mut ParticleObject, up: bool) -> bool {
    let Some(s) = ob.active_mut() else { return false };
    move_item(&mut s.settings.targets, &mut s.settings.active_target, if up { -1 } else { 1 }) }
pub fn dupliob_refresh_exec(ob: &mut ParticleObject, collection_objects: &[&str]) -> bool {
    let Some(s) = ob.active_mut() else { return false };
    s.settings.dupli_objects.retain(|d| collection_objects.contains(&d.object.as_str()));
    for name in collection_objects {
        if !s.settings.dupli_objects.iter().any(|d| d.object == *name) {
            s.settings.dupli_objects.push(DupliObject { object: name.to_string(), weight: 1.0 }); } }
    true }
pub fn dupliob_move_exec(ob: &mut ParticleObject, up: bool) -> bool {
    let Some(s) = ob.active_mut() else { return false };
    move_item(&mut s.settings.dupli_objects, &mut s.settings.active_dupli, if up { -1 } else { 1 }) }
pub fn copy_particle_dupliob_exec(ob: &mut ParticleObject) -> bool {
    let Some(s) = ob.active_mut() else { return false };
    let Some(cur) = s.settings.dupli_objects.get(s.settings.active_dupli).cloned() else { return false };
    s.settings.dupli_objects.insert(s.settings.active_dupli + 1, cur);
    s.settings.active_dupli += 1; true }
pub fn remove_particle_dupliob_exec(ob: &mut ParticleObject) -> bool {
    let Some(s) = ob.active_mut() else { return false };
    if s.settings.dupli_objects.is_empty() { return false; }
    let i = s.settings.active_dupli.min(s.settings.dupli_objects.len() - 1);
    s.settings.dupli_objects.remove(i);
    if s.settings.active_dupli > 0 { s.settings.active_dupli -= 1; } true }
pub fn disconnect_hair_exec(ob: &mut ParticleObject, all: bool) -> usize {
    let mut n = 0;
    for (i, s) in ob.systems.iter_mut().enumerate() {
        if (all || i == ob.active_system) && s.settings.hair && s.hair_connected {
            s.hair_connected = false; n += 1; } } n }
pub fn connect_hair_exec(ob: &mut ParticleObject, all: bool) -> usize {
    let mut n = 0;
    for (i, s) in ob.systems.iter_mut().enumerate() {
        if (all || i == ob.active_system) && s.settings.hair && !s.hair_connected {
            s.hair_connected = true; s.edited = false; n += 1; } } n }
/// Copy systems from active to selected targets; optionally strip targets
/// pointing at the receiving object, and keep only the active system.
pub fn copy_particle_systems_exec(active: &ParticleObject, targets: &mut [ParticleObject],
        _space: CopyParticlesSpace, remove_target_particles: bool, use_active: bool) -> usize {
    let src: Vec<ParticleSystemSlot> = if use_active {
        active.systems.get(active.active_system).cloned().into_iter().collect() }
        else { active.systems.clone() };
    let mut n = 0;
    for t in targets.iter_mut().filter(|t| t.selected && t.editable) {
        let mut copies = src.clone();
        if remove_target_particles { for c in &mut copies {
            c.settings.targets.retain(|tg| tg.object != t.name); } }
        t.systems.extend(copies); n += 1; } n }
pub fn duplicate_particle_system_exec(ob: &mut ParticleObject, duplicate_settings: bool) -> bool {
    let Some(mut copy) = ob.systems.get(ob.active_system).cloned() else { return false };
    copy.name = format!("{}.001", copy.name);
    if duplicate_settings { copy.settings.name = format!("{}.001", copy.settings.name); }
    ob.systems.insert(ob.active_system + 1, copy); ob.active_system += 1; true }
pub fn particle_system_remove_all_exec(ob: &mut ParticleObject) -> usize {
    let n = ob.systems.len(); ob.systems.clear(); ob.active_system = 0; n }
#[cfg(test)] mod tests { use super::*;
    #[test] fn slots_and_lists() { let mut ob = ParticleObject { name:"E".into(), editable:true, ..Default::default() };
        particle_system_add_exec(&mut ob);
        new_particle_target_exec(&mut ob, "T1"); new_particle_target_exec(&mut ob, "T2");
        assert!(target_move_exec(&mut ob, true));
        assert_eq!(ob.systems[0].settings.targets[0].object, "T2");
        assert!(duplicate_particle_system_exec(&mut ob, true));
        assert_eq!(particle_system_remove_all_exec(&mut ob), 2); } }

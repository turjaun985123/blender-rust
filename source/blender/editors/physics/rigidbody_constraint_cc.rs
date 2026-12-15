//! Rust port of `source/blender/editors/physics/rigidbody_constraint.cc` (stand-in types, no copied C++).
pub const ORIGINAL_PATH: &str = "source/blender/editors/physics/rigidbody_constraint.cc";
pub const ORIGINAL_LINES: u32 = 219;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperatorDef { pub idname: &'static str, pub name: &'static str,
    pub description: &'static str, pub poll: &'static str, pub invoke: Option<&'static str>,
    pub flags: &'static [&'static str], pub props: &'static [&'static str] }

pub const OPERATORS: &[OperatorDef] = &[
    OperatorDef { idname: "RIGIDBODY_OT_constraint_add", name: "Add Rigid Body Constraint",
        description: "Add Rigid Body Constraint to active object",
        poll: "operator_rigidbody_con_add_poll", invoke: None,
        flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO"], props: &["type"] },
    OperatorDef { idname: "RIGIDBODY_OT_constraint_remove", name: "Remove Rigid Body Constraint",
        description: "Remove Rigid Body Constraint from Object",
        poll: "operator_rigidbody_con_active_poll", invoke: None,
        flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO"], props: &[] },
];
pub const CONSTRAINTS_COLLECTION: &str = "RigidBodyConstraints";
#[derive(Clone, Debug, PartialEq)]
pub struct Constraint { pub ty: String, pub object1: Option<String>, pub object2: Option<String> }
#[derive(Clone, Debug)]
pub struct SceneObject { pub name: String, pub editable: bool, pub in_scene: bool,
    pub constraint: Option<Constraint> }
#[derive(Clone, Debug, Default)]
pub struct World { pub present: bool, pub constraints_collection: Option<Vec<String>>,
    pub collection_editable: bool, pub collection_override: bool }
#[derive(Clone, Copy, Debug, Default)]
pub struct SceneState { pub present: bool, pub editable: bool, pub override_library: bool }
pub fn operator_rigidbody_constraints_editable_poll(s: &SceneState, w: &World) -> bool {
    s.present && s.editable && !s.override_library
        && !(w.constraints_collection.is_some() && (!w.collection_editable || w.collection_override)) }
pub fn operator_rigidbody_con_active_poll(s: &SceneState, w: &World, active: Option<&SceneObject>) -> bool {
    operator_rigidbody_constraints_editable_poll(s, w)
        && active.is_some_and(|o| o.editable && o.constraint.is_some()) }
pub fn operator_rigidbody_con_add_poll(s: &SceneState, w: &World, active: Option<&SceneObject>) -> bool {
    operator_rigidbody_constraints_editable_poll(s, w) && active.is_some_and(|o| o.editable) }
/// Add constraint; creates the constraints collection on first use.
pub fn ed_rigidbody_constraint_add(world: &mut World, ob: &mut SceneObject, ty: &str)
        -> Result<(), String> {
    if ob.constraint.is_some() {
        return Err(format!("Object '{}' already has a Rigid Body Constraint", ob.name)); }
    let coll = world.constraints_collection.get_or_insert_with(Vec::new);
    if !coll.contains(&ob.name) { coll.push(ob.name.clone()); }
    ob.constraint = Some(Constraint { ty: ty.to_string(), object1: None, object2: None });
    Ok(()) }
pub fn ed_rigidbody_constraint_remove(world: &mut World, ob: &mut SceneObject) {
    ob.constraint = None;
    if let Some(coll) = &mut world.constraints_collection { coll.retain(|n| n != &ob.name); } }
pub fn constraint_add_exec(world: &mut World, ob: &mut SceneObject, ty: &str) -> Result<(), String> {
    if !world.present { return Err("No Rigid Body World to add Rigid Body Constraint to".into()); }
    if !ob.in_scene { return Err("No object in the scene to add Rigid Body Constraint to".into()); }
    ed_rigidbody_constraint_add(world, ob, ty) }
#[cfg(test)] mod tests { use super::*;
    #[test] fn add_remove() { let mut w = World { present: true, collection_editable: true, ..Default::default() };
        let mut ob = SceneObject { name:"E".into(), editable:true, in_scene:true, constraint:None };
        constraint_add_exec(&mut w, &mut ob, "FIXED").unwrap();
        assert!(constraint_add_exec(&mut w, &mut ob, "FIXED").is_err());
        ed_rigidbody_constraint_remove(&mut w, &mut ob); assert!(ob.constraint.is_none()); } }

// Rust port of `source/blender/editors/physics/rigidbody_object.cc` (stand-in types, no copied C++).
pub const ORIGINAL_PATH: &str = "source/blender/editors/physics/rigidbody_object.cc";
pub const ORIGINAL_LINES: u32 = 580;
pub const STATUS: &str = "written-partial: mesh volume evaluation/depsgraph/RNA enum items over stand-ins";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperatorDef { pub idname: &'static str, pub name: &'static str,
    pub description: &'static str, pub poll: &'static str, pub invoke: Option<&'static str>,
    pub flags: &'static [&'static str], pub props: &'static [&'static str] }

pub const OPERATORS: &[OperatorDef] = &[
    OperatorDef { idname: "RIGIDBODY_OT_object_add", name: "Add Rigid Body",
        description: "Add active object as Rigid Body", poll: "operator_rigidbody_add_poll",
        invoke: None, flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO"], props: &["type=RBO_TYPE_ACTIVE"] },
    OperatorDef { idname: "RIGIDBODY_OT_object_remove", name: "Remove Rigid Body",
        description: "Remove Rigid Body settings from Object", poll: "operator_rigidbody_active_poll",
        invoke: None, flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO"], props: &[] },
    OperatorDef { idname: "RIGIDBODY_OT_objects_add", name: "Add Rigid Bodies",
        description: "Add selected objects as Rigid Bodies", poll: "operator_rigidbody_add_poll",
        invoke: None, flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO"], props: &["type=RBO_TYPE_ACTIVE"] },
    OperatorDef { idname: "RIGIDBODY_OT_objects_remove", name: "Remove Rigid Bodies",
        description: "Remove selected objects from Rigid Body simulation",
        poll: "operator_rigidbody_active_poll", invoke: None,
        flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO"], props: &[] },
    OperatorDef { idname: "RIGIDBODY_OT_shape_change", name: "Change Collision Shape",
        description: "Change collision shapes for selected Rigid Body Objects",
        poll: "operator_rigidbody_active_poll", invoke: Some("WM_menu_invoke"),
        flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO"], props: &["type=RB_SHAPE_TRIMESH"] },
    OperatorDef { idname: "RIGIDBODY_OT_mass_calculate", name: "Calculate Mass",
        description: "Automatically calculate mass values for Rigid Body Objects based on volume",
        poll: "operator_rigidbody_active_poll", invoke: Some("WM_enum_search_invoke"),
        flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO"], props: &["material", "density=1.0"] },
];
#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum RigidBodyType { Active, Passive }
#[derive(Clone, Debug, PartialEq)]
pub struct RigidBodyObject { pub ty: RigidBodyType, pub shape: String, pub mass: f32 }
#[derive(Clone, Debug)]
pub struct SceneObject { pub name: String, pub is_mesh: bool, pub editable: bool,
    pub selected: bool, pub in_scene: bool, pub rigidbody: Option<RigidBodyObject>, pub volume: f32 }
#[derive(Clone, Copy, Debug, Default)]
pub struct SceneState { pub present: bool, pub editable: bool, pub override_library: bool,
    pub group_present: bool, pub group_editable: bool, pub group_override: bool }
pub fn operator_rigidbody_editable_poll(s: &SceneState) -> bool {
    s.present && s.editable && !s.override_library
        && !(s.group_present && (!s.group_editable || s.group_override)) }
pub fn operator_rigidbody_active_poll(s: &SceneState, active: Option<&SceneObject>) -> bool {
    operator_rigidbody_editable_poll(s)
        && active.is_some_and(|o| o.editable && o.rigidbody.is_some()) }
pub fn operator_rigidbody_add_poll(s: &SceneState, active: Option<&SceneObject>) -> bool {
    operator_rigidbody_editable_poll(s) && active.is_some_and(|o| o.editable && o.is_mesh) }
pub fn ed_rigidbody_object_add(ob: &mut SceneObject, ty: RigidBodyType) -> bool {
    if ob.rigidbody.is_some() { return false; }
    ob.rigidbody = Some(RigidBodyObject { ty, shape: "RB_SHAPE_TRIMESH".into(), mass: 1.0 }); true }
pub fn ed_rigidbody_object_remove(ob: &mut SceneObject) { ob.rigidbody = None; }
pub fn object_add_exec(ob: &mut SceneObject, ty: RigidBodyType) -> Result<(), &'static str> {
    if !ob.in_scene { return Err("No object in the scene to add Rigid Body to"); }
    if ed_rigidbody_object_add(ob, ty) { Ok(()) } else { Err("OPERATOR_CANCELLED") } }
pub fn objects_add_exec(objects: &mut [SceneObject], ty: RigidBodyType) -> usize {
    let mut n = 0;
    for o in objects.iter_mut().filter(|o| o.selected && o.is_mesh) {
        if ed_rigidbody_object_add(o, ty) { n += 1; }
    }
    n }
pub fn objects_remove_exec(objects: &mut [SceneObject]) -> usize {
    let mut n = 0; for o in objects.iter_mut().filter(|o| o.selected) {
        if o.rigidbody.take().is_some() { n += 1; } } n }
pub fn shape_change_exec(objects: &mut [SceneObject], shape: &str) -> usize {
    let mut n = 0; for o in objects.iter_mut().filter(|o| o.selected) {
        if let Some(rb) = &mut o.rigidbody { rb.shape = shape.to_string(); n += 1; } } n }
/// Material density presets (kg/m^3); index -1 is the Custom entry.
pub const RB_MATERIAL_DENSITY_TABLE: &[(&str, f32)] = &[
    ("Air", 1.0),
    ("Acrylic", 1400.0),
    ("Asphalt (Crushed)", 721.0),
    ("Bark", 240.0),
    ("Beans (Cocoa)", 593.0),
    ("Beans (Soy)", 721.0),
    ("Brick (Pressed)", 2400.0),
    ("Brick (Common)", 2000.0),
    ("Brick (Soft)", 1600.0),
    ("Brass", 8216.0),
    ("Bronze", 8860.0),
    ("Carbon (Solid)", 2146.0),
    ("Cardboard", 689.0),
    ("Cast Iron", 7150.0),
    ("Cement", 1442.0),
    ("Chalk (Solid)", 2499.0),
    ("Concrete", 2320.0),
    ("Charcoal", 208.0),
    ("Cork", 240.0),
    ("Copper", 8933.0),
    ("Garbage", 481.0),
    ("Glass (Broken)", 1940.0),
    ("Glass (Solid)", 2190.0),
    ("Gold", 19282.0),
    ("Granite (Broken)", 1650.0),
    ("Granite (Solid)", 2691.0),
    ("Gravel", 2780.0),
    ("Ice (Crushed)", 593.0),
    ("Ice (Solid)", 919.0),
    ("Iron", 7874.0),
    ("Lead", 11342.0),
    ("Limestone (Broken)", 1554.0),
    ("Limestone (Solid)", 2611.0),
    ("Marble (Broken)", 1570.0),
    ("Marble (Solid)", 2563.0),
    ("Paper", 1201.0),
    ("Peanuts (Shelled)", 641.0),
    ("Peanuts (Not Shelled)", 272.0),
    ("Plaster", 849.0),
    ("Plastic", 1200.0),
    ("Polystyrene", 1050.0),
    ("Rubber", 1522.0),
    ("Silver", 10501.0),
    ("Steel", 7860.0),
    ("Stone", 2515.0),
    ("Stone (Crushed)", 1602.0),
    ("Timber", 610.0),
];
pub fn material_items() -> Vec<(&'static str, i32)> {
    RB_MATERIAL_DENSITY_TABLE.iter().enumerate().map(|(i, (n, _))| (*n, i as i32))
        .chain(std::iter::once(("Custom", -1))).collect() }
pub fn density_for(material: i32, custom_density: f32) -> f32 {
    if material < 0 { custom_density }
    else { RB_MATERIAL_DENSITY_TABLE.get(material as usize)
        .unwrap_or(&RB_MATERIAL_DENSITY_TABLE[0]).1 } }
/// Mass = volume * density for selected rigid bodies; density prop disabled
/// unless Custom (poll_property).
pub fn mass_calculate_exec(objects: &mut [SceneObject], material: i32, custom: f32) -> usize {
    let density = density_for(material, custom); let mut n = 0;
    for o in objects.iter_mut().filter(|o| o.selected) {
        if let Some(rb) = &mut o.rigidbody { rb.mass = o.volume.abs() * density; n += 1; } } n }
pub fn mass_calculate_poll_property(prop_id: &str, material: i32) -> bool {
    !(prop_id == "density" && material >= 0) }
#[cfg(test)] mod tests { use super::*;
    #[test] fn mass() { let mut v = vec![SceneObject { name:"C".into(), is_mesh:true, editable:true,
        selected:true, in_scene:true, volume:2.0,
        rigidbody: Some(RigidBodyObject{ty:RigidBodyType::Active,shape:"BOX".into(),mass:1.0}) }];
        let steel = RB_MATERIAL_DENSITY_TABLE.iter().position(|(n,_)| *n=="Steel").unwrap() as i32;
        mass_calculate_exec(&mut v, steel, 1.0);
        assert_eq!(v[0].rigidbody.as_ref().unwrap().mass, 2.0*7860.0);
        assert!(!mass_calculate_poll_property("density", steel)); } }

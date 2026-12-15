//! Rust port of `source/blender/editors/physics/rigidbody_world.cc` (stand-in types, no copied C++).
pub const ORIGINAL_PATH: &str = "source/blender/editors/physics/rigidbody_world.cc";
pub const ORIGINAL_LINES: u32 = 205;
pub const STATUS: &str = "written";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperatorDef { pub idname: &'static str, pub name: &'static str,
    pub description: &'static str, pub poll: &'static str, pub invoke: Option<&'static str>,
    pub flags: &'static [&'static str], pub props: &'static [&'static str] }

pub const OPERATORS: &[OperatorDef] = &[
    OperatorDef { idname: "RIGIDBODY_OT_world_add", name: "Add Rigid Body World",
        description: "Add Rigid Body simulation world to the current scene",
        poll: "rigidbody_world_add_poll", invoke: None,
        flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO"], props: &[] },
    OperatorDef { idname: "RIGIDBODY_OT_world_remove", name: "Remove Rigid Body World",
        description: "Remove Rigid Body simulation world from the current scene",
        poll: "rigidbody_world_active_poll", invoke: None,
        flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO"], props: &[] },
    OperatorDef { idname: "RIGIDBODY_OT_world_export", name: "Export Rigid Body World",
        description: "Export Rigid Body World to a .bullet file",
        poll: "rigidbody_world_active_poll", invoke: Some("rigidbody_world_export_invoke"),
        flags: &["OPTYPE_REGISTER", "OPTYPE_UNDO"], props: &["filepath", "relative_path"] },
];
pub const DEFAULT_EXPORT_FILE: &str = "rigidbodyworld_export.bullet";
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RigidBodyWorld { pub enabled: bool, pub objects: Vec<String>, pub constraints: Vec<String>,
    pub steps_per_second: i32, pub solver_iterations: i32 }
#[derive(Clone, Debug, Default)]
pub struct Scene { pub editable: bool, pub world: Option<RigidBodyWorld> }
pub fn rigidbody_world_active_poll(s: &Scene) -> bool { s.editable && s.world.is_some() }
pub fn rigidbody_world_add_poll(s: &Scene) -> bool { s.editable && s.world.is_none() }
pub fn world_add_exec(s: &mut Scene) -> bool {
    if s.world.is_some() { return false; }
    s.world = Some(RigidBodyWorld { enabled: true, steps_per_second: 60,
        solver_iterations: 10, ..Default::default() }); true }
pub fn world_remove_exec(s: &mut Scene) -> bool { s.world.take().is_some() }
#[derive(Clone, Debug, Default)]
pub struct ExportProps { pub filepath: Option<String>, pub relative_path: Option<bool> }
/// Invoke: default relative_path from user prefs, filepath to the default name.
pub fn world_export_invoke(props: &mut ExportProps, user_relative_paths: bool) {
    if props.relative_path.is_none() { props.relative_path = Some(user_relative_paths); }
    if props.filepath.is_none() { props.filepath = Some(DEFAULT_EXPORT_FILE.to_string()); } }
/// Serialize a stand-in .bullet payload (header + member names).
pub fn world_export_exec(s: &Scene, props: &ExportProps) -> Result<(String, Vec<u8>), &'static str> {
    let world = s.world.as_ref().ok_or("OPERATOR_CANCELLED")?;
    let path = props.filepath.clone().unwrap_or_else(|| DEFAULT_EXPORT_FILE.to_string());
    let mut bytes = b"BULLET".to_vec();
    for name in world.objects.iter().chain(&world.constraints) {
        bytes.extend_from_slice(name.as_bytes()); bytes.push(0); }
    Ok((path, bytes)) }
#[cfg(test)] mod tests { use super::*;
    #[test] fn lifecycle() { let mut s = Scene { editable: true, world: None };
        assert!(rigidbody_world_add_poll(&s)); assert!(world_add_exec(&mut s));
        assert!(rigidbody_world_active_poll(&s));
        let mut p = ExportProps::default(); world_export_invoke(&mut p, true);
        assert_eq!(p.filepath.as_deref(), Some(DEFAULT_EXPORT_FILE));
        assert!(world_remove_exec(&mut s)); } }

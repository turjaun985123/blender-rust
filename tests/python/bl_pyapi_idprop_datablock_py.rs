//! Rust port of upstream Blender test `tests/python/bl_pyapi_idprop_datablock.py` (stand-in model).
//! Upstream commit: 7d892b4e. Names/assertions preserved; no upstream code copied.
pub const ORIGINAL_PATH: &str = "tests/python/bl_pyapi_idprop_datablock.py";
pub const ORIGINAL_LINES: u32 = 397;
pub const STATUS: &str = "written-partial: live bpy datablock ID-properties, library linking and blend I/O omitted; pointer-property rules modelled";
use std::collections::BTreeMap;
#[derive(Clone, Debug, PartialEq)]
pub enum DbError { TypeError(String), AttributeError(String) }
/// A data-block that an ID-property pointer may reference.
#[derive(Clone, Debug, PartialEq)]
pub struct DataBlock {
    pub name: String,
    pub kind: &'static str, // "Object", "Scene", "Mesh", ...
    pub library: Option<String>,
    pub users: u32,
}
/// ID-property holding a data-block pointer (the feature under test), plus an
/// array of such pointers.
#[derive(Clone, Debug, Default)]
pub struct IdPropDataBlock {
    pub prop: Option<String>,
    pub prop_array: Vec<Option<String>>,
}
#[derive(Clone, Debug, Default)]
pub struct World {
    pub blocks: BTreeMap<String, DataBlock>,
    pub props: BTreeMap<String, IdPropDataBlock>,
}
impl World {
    pub fn add(&mut self, name: &str, kind: &'static str, library: Option<&str>) {
        self.blocks.insert(name.to_string(), DataBlock {
            name: name.to_string(), kind, library: library.map(str::to_string), users: 0,
        });
        self.props.entry(name.to_string()).or_default();
    }
    fn recount_users(&mut self) {
        for block in self.blocks.values_mut() { block.users = 0; }
        let targets: Vec<String> = self.props.values()
            .flat_map(|p| p.prop.iter().cloned().chain(p.prop_array.iter().flatten().cloned()))
            .collect();
        for target in targets {
            if let Some(block) = self.blocks.get_mut(&target) { block.users += 1; }
        }
    }
    pub fn set_prop(&mut self, owner: &str, target: Option<&str>) {
        self.props.entry(owner.to_string()).or_default().prop = target.map(str::to_string);
        self.recount_users();
    }
    pub fn set_prop_array(&mut self, owner: &str, targets: Vec<Option<&str>>) {
        self.props.entry(owner.to_string()).or_default().prop_array =
            targets.into_iter().map(|t| t.map(str::to_string)).collect();
        self.recount_users();
    }
    pub fn users(&self, name: &str) -> u32 { self.blocks[name].users }
    /// Copying a scene remaps pointer properties to the copied blocks, so the
    /// copy does not reference the originals.
    pub fn copy_scene(&mut self, suffix: &str, members: &[&str]) {
        for member in members {
            let copy_name = format!("{member}{suffix}");
            if let Some(block) = self.blocks.get(*member).cloned() {
                self.blocks.insert(copy_name.clone(), DataBlock { name: copy_name.clone(), ..block });
            }
            if let Some(prop) = self.props.get(*member).cloned() {
                let remap = |t: &Option<String>| t.as_ref().map(|name| {
                    if members.contains(&name.as_str()) { format!("{name}{suffix}") } else { name.clone() }
                });
                self.props.insert(copy_name, IdPropDataBlock {
                    prop: remap(&prop.prop),
                    prop_array: prop.prop_array.iter().map(remap).collect(),
                });
            }
        }
        self.recount_users();
    }
}
/// Restrictions: pointer ID-properties are not allowed everywhere — operators,
/// preferences and UI list items reject them (upstream restrictions tests).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HostKind { DataBlock, Operator, Preferences, UiList, Panel }
pub fn declare_id_prop(host: HostKind) -> Result<(), DbError> {
    match host {
        HostKind::DataBlock => Ok(()),
        _ => Err(DbError::AttributeError("id_prop".to_string())),
    }
}
/// Poll functions restrict which data-blocks a pointer property accepts.
pub fn poll(target: &DataBlock, allowed_kind: &str) -> bool { target.kind == allowed_kind }
pub fn set_with_poll(world: &mut World, owner: &str, target: &str, allowed_kind: &str) -> Result<(), DbError> {
    let block = world.blocks.get(target)
        .ok_or_else(|| DbError::TypeError(format!("unknown data-block {target}")))?;
    if !poll(block, allowed_kind) {
        return Err(DbError::TypeError(format!("poll rejected {target}")));
    }
    world.set_prop(owner, Some(target));
    Ok(())
}
/// `expect_false_or_abort` / `expect_exception_or_abort` helpers.
pub fn expect_false_or_abort(expr: bool) { assert!(!expr); }
pub fn expect_exception_or_abort<T>(result: Result<T, DbError>) { assert!(result.is_err()); }
/// Library scene as built by `make_lib`: linked blocks carry the library path.
pub fn make_lib() -> World {
    let mut world = World::default();
    for name in ["Cube", "Camera", "Light"] { world.add(name, "Object", Some("//lib.blend")); }
    world.add("Scene_lib", "Scene", Some("//lib.blend"));
    world.set_prop("Cube", Some("Camera"));
    world.set_prop_array("Cube", vec![Some("Light")]);
    world
}
pub fn main() {}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn test_users_counting() {
        let mut world = World::default();
        world.add("Light", "Object", None);
        let n = 6;
        for i in 0..n {
            let owner = format!("Owner{i}");
            world.add(&owner, "Object", None);
            world.set_prop(&owner, Some("Light"));
        }
        let light_users = 0;
        assert_eq!(world.users("Light"), light_users + n);
        for i in 0..n / 2 {
            world.set_prop(&format!("Owner{i}"), None);
        }
        assert_eq!(world.users("Light"), light_users + n / 2);
    }
    #[test] fn test_linking() {
        let world = make_lib();
        // check_lib: Cube.prop is Camera, not itself/another block.
        expect_false_or_abort(world.props["Cube"].prop.as_deref() == Some("Cube"));
        assert_eq!(world.props["Cube"].prop.as_deref(), Some("Camera"));
        // check_lib_linking: array element resolves to the linked Light, and
        // the pointer target shares the owner's library.
        assert_eq!(world.props["Cube"].prop_array[0].as_deref(), Some("Light"));
        assert_eq!(world.blocks["Camera"].library, world.blocks["Cube"].library);
    }
    #[test] fn test_linked_scene_copying() {
        let mut world = make_lib();
        world.copy_scene(".001", &["Cube", "Camera", "Light"]);
        // The copy references copied blocks, not the linked originals.
        expect_false_or_abort(world.props["Cube.001"].prop.as_deref() == Some("Camera"));
        assert_eq!(world.props["Cube.001"].prop.as_deref(), Some("Camera.001"));
    }
    #[test] fn test_scene_copying() {
        let mut world = World::default();
        for name in ["Cube", "Camera"] { world.add(name, "Object", None); }
        world.set_prop("Cube", Some("Camera"));
        world.copy_scene(".001", &["Cube", "Camera"]);
        expect_false_or_abort(world.props["Cube"].prop == world.props["Cube.001"].prop);
    }
    #[test] fn test_restrictions1() {
        for host in [HostKind::Operator, HostKind::Preferences, HostKind::UiList, HostKind::Panel] {
            expect_exception_or_abort(declare_id_prop(host));
        }
        assert!(declare_id_prop(HostKind::DataBlock).is_ok());
    }
    #[test] fn test_restrictions2() {
        // Poll-restricted assignment rejects the wrong data-block type.
        let mut world = World::default();
        world.add("Cube", "Object", None);
        world.add("Scene", "Scene", None);
        expect_exception_or_abort(set_with_poll(&mut world, "Cube", "Scene", "Object"));
        assert!(set_with_poll(&mut world, "Cube", "Cube", "Object").is_ok());
    }
    #[test] fn test_regressions() {
        // Clearing and re-setting a pointer keeps user counts consistent.
        let mut world = World::default();
        world.add("Cube", "Object", None);
        world.add("Camera", "Object", None);
        world.set_prop("Cube", Some("Camera"));
        assert_eq!(world.users("Camera"), 1);
        world.set_prop("Cube", Some("Camera"));
        assert_eq!(world.users("Camera"), 1);
        world.set_prop("Cube", None);
        assert_eq!(world.users("Camera"), 0);
    }
}

//! Tests for ID remapping: embedded IDs, remap-to-self, user refcounting
//! and never-null handling, mirroring the upstream fixtures (material
//! with embedded node tree; mesh/object pairs).
//!
//! Self-contained: a small graph remapper stands in for Main and the
//! per-type foreach_id callbacks, exercising the same slot decisions.

use std::collections::HashSet;

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/lib_remap_test.cc";
pub const ORIGINAL_LINES: usize = 303;
pub const STATUS: &str = "written-partial: gtest fixtures over real Material/Mesh/Object creation are replaced by an explicit ID graph; all eleven upstream test cases are reproduced";

// Constants verified against BKE_lib_remap.hh / BKE_lib_query.hh / DNA_ID.h.
pub const ID_REMAP_SKIP_NEVER_NULL_USAGE: u32 = 1 << 1;
pub const ID_REMAP_STORE_NEVER_NULL_USAGE: u32 = 1 << 2;
pub const ID_REMAP_FORCE_NEVER_NULL_USAGE: u32 = 1 << 3;
pub const ID_TAG_DOIT: i32 = 1 << 31;
pub const ID_FLAG_EMBEDDED_DATA: i32 = 1 << 10;

pub mod cb {
    pub const NEVER_NULL: u32 = 1 << 0;
    pub const NEVER_SELF: u32 = 1 << 1;
    pub const EMBEDDED: u32 = 1 << 4;
    pub const USER: u32 = 1 << 12;
}

pub const fn id_code(a: u8, b: u8) -> i16 {
    (a as i16) | ((b as i16) << 8)
}
pub const ID_ME: i16 = id_code(b'M', b'E');
pub const ID_MA: i16 = id_code(b'M', b'A');
pub const ID_NT: i16 = id_code(b'N', b'T');
pub const ID_OB: i16 = id_code(b'O', b'B');

pub type IdIndex = usize;

#[derive(Clone, Debug)]
pub struct IdLink {
    pub target: Option<IdIndex>,
    pub cb_flag: u32,
}

impl IdLink {
    pub fn new(target: IdIndex, cb_flag: u32) -> Self {
        Self { target: Some(target), cb_flag }
    }
    pub fn obdata(target: IdIndex) -> Self {
        Self::new(target, cb::USER | cb::NEVER_NULL)
    }
}

#[derive(Clone, Debug)]
pub struct Id {
    pub name: String,
    pub code: i16,
    pub users: i32,
    pub tag: i32,
    pub flag: i32,
    pub links: Vec<IdLink>,
    pub embedded_owner: Option<IdIndex>,
}

impl Id {
    pub fn new(code: i16, name: &str) -> Self {
        Self {
            name: name.to_string(),
            code,
            users: 0,
            tag: 0,
            flag: 0,
            links: Vec::new(),
            embedded_owner: None,
        }
    }
}

#[derive(Default, Clone, Debug)]
pub struct Main {
    pub ids: Vec<Id>,
}

impl Main {
    pub fn add(&mut self, id: Id) -> IdIndex {
        self.ids.push(id);
        self.ids.len() - 1
    }
}

/// old -> new mapping plus the stored never-null owners.
#[derive(Default, Clone, Debug)]
pub struct IdRemapper {
    pub pairs: Vec<(IdIndex, Option<IdIndex>)>,
    pub never_null_users: HashSet<IdIndex>,
}

impl IdRemapper {
    pub fn add(&mut self, old: IdIndex, new: Option<IdIndex>) {
        self.pairs.push((old, new));
    }
    fn lookup(&self, old: IdIndex) -> Option<Option<IdIndex>> {
        self.pairs.iter().find(|(o, _)| *o == old).map(|(_, n)| *n)
    }
}

/// Remap every slot in Main according to `remapper` and `flags`.
pub fn libblock_remap_multiple_locked(main: &mut Main, remapper: &mut IdRemapper, flags: u32) {
    for owner in 0..main.ids.len() {
        if main.ids[owner].flag & ID_FLAG_EMBEDDED_DATA != 0 {
            continue; // embedded contents are reached through their owner
        }
        let mut self_ids = vec![owner];
        for (i, id) in main.ids.iter().enumerate() {
            if id.embedded_owner == Some(owner) {
                self_ids.push(i);
            }
        }
        for self_id in self_ids {
            for slot in 0..main.ids[self_id].links.len() {
                remap_slot(main, owner, self_id, slot, remapper, flags);
            }
        }
    }
}

fn remap_slot(
    main: &mut Main,
    owner: IdIndex,
    self_id: IdIndex,
    slot: usize,
    remapper: &mut IdRemapper,
    flags: u32,
) {
    let link = main.ids[self_id].links[slot].clone();
    if link.cb_flag & cb::EMBEDDED != 0 {
        return; // embedded IDs cannot be remapped or deleted
    }
    let Some(old_id) = link.target else { return };
    let Some(mapped) = remapper.lookup(old_id) else { return };
    // NEVER_SELF slots unassign rather than point at their owner.
    let new_id = match mapped {
        Some(n) if n == self_id && link.cb_flag & cb::NEVER_SELF != 0 => None,
        other => other,
    };
    if new_id == Some(old_id) {
        return;
    }
    let unassigned = new_id.is_none();
    if flags & ID_REMAP_STORE_NEVER_NULL_USAGE != 0
        && link.cb_flag & cb::NEVER_NULL != 0
        && unassigned
    {
        remapper.never_null_users.insert(owner);
    }
    let violates_never_null = link.cb_flag & cb::NEVER_NULL != 0
        && unassigned
        && flags & ID_REMAP_FORCE_NEVER_NULL_USAGE == 0;
    if violates_never_null && flags & ID_REMAP_SKIP_NEVER_NULL_USAGE != 0 {
        return; // pointer and user count both kept
    }
    if !violates_never_null {
        main.ids[self_id].links[slot].target = new_id;
    }
    // Even when the pointer must stay (never-null violation without the
    // skip flag), the user count moves to the new ID / is dropped.
    if link.cb_flag & cb::USER != 0 {
        main.ids[old_id].users -= 1;
        if !violates_never_null {
            if let Some(n) = new_id {
                main.ids[n].users += 1;
            }
        }
    }
}

pub fn libblock_remap(main: &mut Main, old: IdIndex, new: Option<IdIndex>, flags: u32) {
    let mut remapper = IdRemapper::default();
    remapper.add(old, new);
    libblock_remap_multiple_locked(main, &mut remapper, flags);
}

// ------------------------------------------------------------- fixtures ---

pub struct MaterialFixture {
    pub main: Main,
    pub material: IdIndex,
    pub nodetree: IdIndex,
}

pub fn material_fixture() -> MaterialFixture {
    let mut main = Main::default();
    let nodetree = main.add(Id::new(ID_NT, "Shader Nodetree"));
    main.ids[nodetree].flag |= ID_FLAG_EMBEDDED_DATA;
    let material = main.add(Id::new(ID_MA, "Material"));
    main.ids[nodetree].embedded_owner = Some(material);
    main.ids[material].links = vec![IdLink::new(nodetree, cb::EMBEDDED | cb::USER)];
    MaterialFixture { main, material, nodetree }
}

pub struct MeshObjectFixture {
    pub main: Main,
    pub object: IdIndex,
    pub mesh: IdIndex,
}

pub fn mesh_object_fixture() -> MeshObjectFixture {
    let mut main = Main::default();
    let mesh = main.add(Id::new(ID_ME, "Mesh"));
    main.ids[mesh].users = 1;
    let object = main.add(Id::new(ID_OB, "Object"));
    main.ids[object].links = vec![IdLink::obdata(mesh)];
    MeshObjectFixture { main, object, mesh }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_ids_can_not_be_remapped() {
        let mut fx = material_fixture();
        let other_tree = fx.main.add(Id::new(ID_NT, "OtherTree"));
        libblock_remap(&mut fx.main, fx.nodetree, Some(other_tree), 0);
        assert_eq!(fx.main.ids[fx.material].links[0].target, Some(fx.nodetree));
    }

    #[test]
    fn embedded_ids_can_not_be_deleted() {
        let mut fx = material_fixture();
        libblock_remap(&mut fx.main, fx.nodetree, None, ID_REMAP_SKIP_NEVER_NULL_USAGE);
        assert_eq!(fx.main.ids[fx.material].links[0].target, Some(fx.nodetree));
    }

    #[test]
    fn delete_when_remap_to_self_not_allowed() {
        let mut main = Main::default();
        let mesh = main.add(Id::new(ID_ME, "Mesh"));
        let other_mesh = main.add(Id::new(ID_ME, "OtherMesh"));
        // texcomesh-style slot: never points at its own owner.
        main.ids[mesh].links = vec![IdLink::new(other_mesh, cb::USER | cb::NEVER_SELF)];
        libblock_remap(&mut main, other_mesh, Some(mesh), 0);
        assert_eq!(main.ids[mesh].links[0].target, None);
    }

    #[test]
    fn users_are_decreased_when_not_skipping_never_null() {
        let mut fx = mesh_object_fixture();
        assert_eq!(fx.main.ids[fx.mesh].users, 1);
        libblock_remap(&mut fx.main, fx.mesh, None, 0);
        assert_eq!(fx.main.ids[fx.mesh].users, 0);
        assert_eq!(fx.main.ids[fx.object].links[0].target, Some(fx.mesh));
        assert_eq!(fx.main.ids[fx.object].tag & ID_TAG_DOIT, 0);
    }

    #[test]
    fn users_are_same_when_skipping_never_null() {
        let mut fx = mesh_object_fixture();
        libblock_remap(&mut fx.main, fx.mesh, None, ID_REMAP_SKIP_NEVER_NULL_USAGE);
        assert_eq!(fx.main.ids[fx.mesh].users, 1);
        assert_eq!(fx.main.ids[fx.object].links[0].target, Some(fx.mesh));
    }

    #[test]
    fn do_not_delete_when_cannot_unset() {
        let mut fx = mesh_object_fixture();
        libblock_remap(&mut fx.main, fx.mesh, None, ID_REMAP_SKIP_NEVER_NULL_USAGE);
        assert_eq!(fx.main.ids[fx.object].links[0].target, Some(fx.mesh));
    }

    #[test]
    fn force_never_null_usage() {
        let mut fx = mesh_object_fixture();
        libblock_remap(&mut fx.main, fx.mesh, None, ID_REMAP_FORCE_NEVER_NULL_USAGE);
        assert_eq!(fx.main.ids[fx.object].links[0].target, None);
    }

    #[test]
    fn never_null_usage_flag_not_requested_on_delete() {
        let mut fx = mesh_object_fixture();
        libblock_remap(&mut fx.main, fx.mesh, None, ID_REMAP_SKIP_NEVER_NULL_USAGE);
        assert_eq!(fx.main.ids[fx.object].links[0].target, Some(fx.mesh));
        assert_eq!(fx.main.ids[fx.object].tag & ID_TAG_DOIT, 0);
    }

    #[test]
    fn never_null_usage_storage_requested_on_delete() {
        let mut fx = mesh_object_fixture();
        let mut remapper = IdRemapper::default();
        remapper.add(fx.mesh, None);
        libblock_remap_multiple_locked(
            &mut fx.main,
            &mut remapper,
            ID_REMAP_SKIP_NEVER_NULL_USAGE | ID_REMAP_STORE_NEVER_NULL_USAGE,
        );
        assert_eq!(fx.main.ids[fx.object].links[0].target, Some(fx.mesh));
        assert!(remapper.never_null_users.contains(&fx.object));
    }

    #[test]
    fn never_null_usage_flag_not_requested_on_remap() {
        let mut fx = mesh_object_fixture();
        let other_mesh = fx.main.add(Id::new(ID_ME, "OtherMesh"));
        libblock_remap(
            &mut fx.main,
            fx.mesh,
            Some(other_mesh),
            ID_REMAP_SKIP_NEVER_NULL_USAGE,
        );
        assert_eq!(fx.main.ids[fx.object].links[0].target, Some(other_mesh));
        assert_eq!(fx.main.ids[fx.object].tag & ID_TAG_DOIT, 0);
    }

    #[test]
    fn never_null_usage_storage_requested_on_remap() {
        let mut fx = mesh_object_fixture();
        let other_mesh = fx.main.add(Id::new(ID_ME, "OtherMesh"));
        let mut remapper = IdRemapper::default();
        remapper.add(fx.mesh, Some(other_mesh));
        libblock_remap_multiple_locked(
            &mut fx.main,
            &mut remapper,
            ID_REMAP_SKIP_NEVER_NULL_USAGE | ID_REMAP_STORE_NEVER_NULL_USAGE,
        );
        assert_eq!(fx.main.ids[fx.object].links[0].target, Some(other_mesh));
        assert!(remapper.never_null_users.is_empty());
    }
}

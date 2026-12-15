// Tests for ID querying: basic / recursive / sub-data walks and direct
// vs recursive unused-ID detection, mirroring the upstream fixtures
// (scene + master collection + object/target/mesh; material with an
// embedded node tree whose node holds an ID custom property; and the
// unused-ID fixture with local, linked and mixed disconnected islands).
//
// Self-contained: a small graph engine stands in for Main and the
// per-type foreach_id callbacks, so the assertions exercise the same
// walk and unused-detection semantics.

use std::collections::{HashMap, HashSet};

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/lib_query_test.cc";
pub const ORIGINAL_LINES: usize = 685;
pub const STATUS: &str = "written-partial: gtest fixtures over real Scene/Object/Mesh/Material/node-tree creation and Main relations cache are replaced by an explicit ID graph; all five upstream test cases and their expected counts are reproduced";

// Constants verified against DNA_ID.h / BKE_lib_query.hh / BKE_idtype.hh.
pub const ID_TAG_DOIT: i32 = 1 << 31;
pub const ID_FLAG_FAKEUSER: i32 = 1 << 9;
pub const ID_FLAG_EMBEDDED_DATA: i32 = 1 << 10;
pub const IDTYPE_FLAGS_NEVER_UNUSED: u32 = 1 << 6;

pub mod cb {
    pub const NOP: u32 = 0;
    pub const INDIRECT_USAGE: u32 = 1 << 2;
    pub const EMBEDDED: u32 = 1 << 4;
    pub const LOOPBACK: u32 = 1 << 6;
    pub const USER: u32 = 1 << 12;
    pub const USER_ONE: u32 = 1 << 13;
}
pub mod walk {
    pub const NOP: u32 = 0;
    pub const READONLY: u32 = 1 << 0;
    pub const RECURSE: u32 = 1 << 1;
}
pub const RET_NOP: u32 = 0;

pub const fn id_code(a: u8, b: u8) -> i16 {
    (a as i16) | ((b as i16) << 8)
}
pub const ID_LI: i16 = id_code(b'L', b'I');
pub const ID_OB: i16 = id_code(b'O', b'B');
pub const ID_GR: i16 = id_code(b'G', b'R');
pub const ID_ME: i16 = id_code(b'M', b'E');
pub const ID_MA: i16 = id_code(b'M', b'A');
pub const ID_WO: i16 = id_code(b'W', b'O');
pub const ID_SCE: i16 = id_code(b'S', b'C');
pub const ID_NT: i16 = id_code(b'N', b'T');

// eID_Index positions (DNA_ID.h).
pub const INDEX_ID_LI: usize = 0;
pub const INDEX_ID_MA: usize = 11;
pub const INDEX_ID_WO: usize = 13;
pub const INDEX_ID_ME: usize = 19;
pub const INDEX_ID_OB: usize = 34;
pub const INDEX_ID_SCE: usize = 40;
pub const INDEX_ID_NULL: usize = 44;
pub const INDEX_ID_MAX: usize = INDEX_ID_NULL + 1;

fn idcode_to_index(code: i16) -> usize {
    match code {
        ID_LI => INDEX_ID_LI,
        ID_MA => INDEX_ID_MA,
        ID_WO => INDEX_ID_WO,
        ID_ME => INDEX_ID_ME,
        ID_OB => INDEX_ID_OB,
        ID_SCE => INDEX_ID_SCE,
        _ => INDEX_ID_NULL,
    }
}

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
    pub fn user(target: IdIndex) -> Self {
        Self::new(target, cb::USER)
    }
}

#[derive(Clone, Debug)]
pub struct Id {
    pub name: String,
    pub code: i16,
    pub lib: Option<IdIndex>,
    pub users: i32,
    pub tag: i32,
    pub flag: i32,
    pub type_flags: u32,
    pub links: Vec<IdLink>,
    pub embedded_owner: Option<IdIndex>,
}

impl Id {
    pub fn new(code: i16, name: &str) -> Self {
        Self {
            name: name.to_string(),
            code,
            lib: None,
            users: 0,
            tag: 0,
            flag: 0,
            // Scene and Library ID types carry IDTYPE_FLAGS_NEVER_UNUSED
            // upstream (scene.cc / library.cc), making them enforced-used
            // roots for recursive unused-ID detection.
            type_flags: if code == ID_SCE || code == ID_LI {
                IDTYPE_FLAGS_NEVER_UNUSED
            } else {
                0
            },
            links: Vec::new(),
            embedded_owner: None,
        }
    }
    pub fn is_linked(&self) -> bool {
        self.lib.is_some()
    }
    pub fn is_embedded(&self) -> bool {
        self.flag & ID_FLAG_EMBEDDED_DATA != 0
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
    pub fn add_in_lib(&mut self, code: i16, name: &str, lib: Option<IdIndex>) -> IdIndex {
        let mut id = Id::new(code, name);
        id.lib = lib;
        self.add(id)
    }
    /// Recompute refcounts from USER links (embedded contents included).
    pub fn refcount_recompute(&mut self) {
        for id in &mut self.ids {
            id.users = 0;
        }
        let mut counts = vec![0i32; self.ids.len()];
        for id in &self.ids {
            for link in &id.links {
                if link.cb_flag & cb::USER != 0 {
                    if let Some(t) = link.target {
                        counts[t] += 1;
                    }
                }
            }
        }
        for (id, count) in self.ids.iter_mut().zip(counts) {
            id.users = count;
            if id.flag & ID_FLAG_FAKEUSER != 0 {
                id.users += 1;
            }
        }
    }
}

pub struct CallbackData<'a> {
    pub owner_id: IdIndex,
    pub self_id: IdIndex,
    pub target: Option<IdIndex>,
    pub cb_flag: u32,
    replacement: &'a mut Option<Option<IdIndex>>,
}

impl CallbackData<'_> {
    pub fn set_target(&mut self, new: Option<IdIndex>) {
        *self.replacement = Some(new);
    }
}

/// foreach_id walk: embedded IDs are descended into inline, or deferred
/// under RECURSE where each ID is processed once.
pub fn library_foreach_id_link<F: FnMut(&mut CallbackData) -> u32>(
    main: &mut Main,
    root: IdIndex,
    flag: u32,
    callback: &mut F,
) {
    let recurse = flag & walk::RECURSE != 0;
    let mut handled: HashSet<IdIndex> = HashSet::new();
    let mut todo = vec![root];
    if recurse {
        handled.insert(root);
    }
    while let Some(id) = todo.pop() {
        let owner = if main.ids[id].is_embedded() {
            main.ids[id].embedded_owner.unwrap_or(id)
        } else {
            id
        };
        let generic = if main.ids[id].is_linked() { cb::INDIRECT_USAGE } else { cb::NOP };
        let links = main.ids[id].links.clone();
        for (slot, link) in links.iter().enumerate() {
            let mut replacement = None;
            {
                let mut data = CallbackData {
                    owner_id: owner,
                    self_id: id,
                    target: link.target,
                    cb_flag: link.cb_flag | generic,
                    replacement: &mut replacement,
                };
                callback(&mut data);
            }
            if flag & walk::READONLY == 0 && !recurse {
                if let Some(new) = replacement {
                    main.ids[id].links[slot].target = new;
                }
            }
            if let Some(target) = link.target {
                if link.cb_flag & cb::EMBEDDED != 0 {
                    if recurse {
                        if handled.insert(target) {
                            todo.push(target);
                        }
                    } else {
                        walk_embedded(main, owner, target, generic, callback);
                    }
                } else if recurse && handled.insert(target) {
                    todo.push(target);
                }
            }
        }
        if !recurse {
            break;
        }
    }
}

fn walk_embedded<F: FnMut(&mut CallbackData) -> u32>(
    main: &mut Main,
    owner: IdIndex,
    embedded: IdIndex,
    generic: u32,
    callback: &mut F,
) {
    for link in main.ids[embedded].links.clone() {
        let mut replacement = None;
        let mut data = CallbackData {
            owner_id: owner,
            self_id: embedded,
            target: link.target,
            cb_flag: link.cb_flag | generic,
            replacement: &mut replacement,
        };
        callback(&mut data);
    }
}

pub fn library_foreach_subdata_id<F: FnMut(&mut CallbackData) -> u32>(
    owner: IdIndex,
    self_id: IdIndex,
    slots: &[IdLink],
    callback: &mut F,
) {
    for link in slots {
        let mut replacement = None;
        let mut data = CallbackData {
            owner_id: owner,
            self_id,
            target: link.target,
            cb_flag: link.cb_flag,
            replacement: &mut replacement,
        };
        callback(&mut data);
    }
}

// --------------------------------------------------------- unused IDs -----

#[derive(Clone, Debug)]
pub struct LibQueryUnusedIdsData {
    pub do_local_ids: bool,
    pub do_linked_ids: bool,
    pub do_recursive: bool,
    pub num_total: [i32; INDEX_ID_MAX],
    pub num_local: [i32; INDEX_ID_MAX],
    pub num_linked: [i32; INDEX_ID_MAX],
}

// Manual `Default`: `[i32; 45]` has no derived `Default` (only arrays of
// up to 32 elements implement it).
impl Default for LibQueryUnusedIdsData {
    fn default() -> Self {
        Self {
            do_local_ids: false,
            do_linked_ids: false,
            do_recursive: false,
            num_total: [0; INDEX_ID_MAX],
            num_local: [0; INDEX_ID_MAX],
            num_linked: [0; INDEX_ID_MAX],
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Status {
    Unknown,
    Used,
    Unused,
}

pub fn lib_query_unused_ids_tag(main: &mut Main, tag: i32, params: &mut LibQueryUnusedIdsData) {
    params.num_total = [0; INDEX_ID_MAX];
    params.num_local = [0; INDEX_ID_MAX];
    params.num_linked = [0; INDEX_ID_MAX];
    let mut status: HashMap<IdIndex, Status> = HashMap::new();
    let enforced = |main: &Main, i: IdIndex| -> bool {
        let id = &main.ids[i];
        (!params.do_linked_ids && id.is_linked())
            || (!params.do_local_ids && !id.is_linked())
            || id.flag & ID_FLAG_FAKEUSER != 0
            || id.type_flags & IDTYPE_FLAGS_NEVER_UNUSED != 0
    };
    for i in 0..main.ids.len() {
        if main.ids[i].is_embedded() {
            continue;
        }
        let s = if enforced(main, i) {
            Status::Used
        } else if main.ids[i].users == 0 {
            Status::Unused
        } else if params.do_recursive {
            Status::Unknown
        } else {
            Status::Used
        };
        status.insert(i, s);
    }
    if params.do_recursive {
        for s in status.values_mut() {
            if *s != Status::Used {
                *s = Status::Unused;
            }
        }
    }
    // Promote dependencies of used IDs: USER/USER_ONE usages in recursive
    // mode, only the linked-object exception in direct mode.
    let required = if params.do_recursive { cb::USER | cb::USER_ONE } else { cb::NOP };
    let mut todo: Vec<IdIndex> = status
        .iter()
        .filter(|(_, s)| **s == Status::Used)
        .map(|(&i, _)| i)
        .collect();
    // Snapshot the linked-object exception per ID up front: the walk
    // below borrows `main` mutably, so the callback cannot also read it.
    // The walk is READONLY and nothing mutates `main` during this loop,
    // so the snapshot is identical to reading `main.ids[to]` inline.
    let linked_object: Vec<bool> = main
        .ids
        .iter()
        .map(|id| id.code == ID_OB && id.is_linked())
        .collect();
    while let Some(current) = todo.pop() {
        let mut found = Vec::new();
        library_foreach_id_link(main, current, walk::READONLY, &mut |data| {
            if data.cb_flag & (cb::LOOPBACK | cb::EMBEDDED) == 0 {
                if let Some(to) = data.target {
                    let exception = linked_object[to];
                    if to != data.owner_id
                        && status.get(&to).copied() != Some(Status::Used)
                        && (data.cb_flag & required != 0 || exception)
                    {
                        found.push(to);
                    }
                }
            }
            RET_NOP
        });
        for to in found {
            if status.get(&to).copied() != Some(Status::Used) && !main.ids[to].is_embedded() {
                status.insert(to, Status::Used);
                todo.push(to);
            }
        }
    }
    for i in 0..main.ids.len() {
        if status.get(&i).copied() == Some(Status::Unused) {
            main.ids[i].tag |= tag;
            let ti = idcode_to_index(main.ids[i].code);
            params.num_total[INDEX_ID_NULL] += 1;
            params.num_total[ti] += 1;
            let bucket = if main.ids[i].is_linked() {
                &mut params.num_linked
            } else {
                &mut params.num_local
            };
            bucket[INDEX_ID_NULL] += 1;
            bucket[ti] += 1;
        } else {
            main.ids[i].tag &= !tag;
        }
    }
}

// ------------------------------------------------------------- fixtures ---

pub struct WholeIdFixture {
    pub main: Main,
    pub scene: IdIndex,
    pub object: IdIndex,
    pub target: IdIndex,
    pub mesh: IdIndex,
}

pub fn whole_id_fixture() -> WholeIdFixture {
    let mut main = Main::default();
    let mesh = main.add(Id::new(ID_ME, "IDLibQueryMesh"));
    let object = main.add(Id::new(ID_OB, "IDLibQueryObject"));
    let target = main.add(Id::new(ID_OB, "IDLibQueryTarget"));
    let collection = main.add(Id::new(ID_GR, "Master Collection"));
    main.ids[collection].flag |= ID_FLAG_EMBEDDED_DATA;
    let scene = main.add(Id::new(ID_SCE, "IDLibQueryScene"));
    main.ids[collection].embedded_owner = Some(scene);
    main.ids[collection].links = vec![
        IdLink::user(object),
        IdLink::user(target),
        IdLink::new(scene, cb::LOOPBACK),
    ];
    main.ids[scene].links = vec![IdLink::new(collection, cb::EMBEDDED)];
    main.ids[object].links = vec![IdLink::user(mesh)];
    WholeIdFixture { main, scene, object, target, mesh }
}

pub struct SubDataFixture {
    pub whole: WholeIdFixture,
    pub material: IdIndex,
    pub nodetree: IdIndex,
    /// The node's ID custom-property slot.
    pub node_slots: Vec<IdLink>,
}

pub fn subdata_fixture() -> SubDataFixture {
    let mut whole = whole_id_fixture();
    let nodetree = whole.main.add(Id::new(ID_NT, "Shader Nodetree"));
    whole.main.ids[nodetree].flag |= ID_FLAG_EMBEDDED_DATA;
    let material = whole.main.add(Id::new(ID_MA, "Material"));
    whole.main.ids[nodetree].embedded_owner = Some(material);
    whole.main.ids[material].links = vec![IdLink::new(nodetree, cb::EMBEDDED)];
    // Node custom property referencing the target object.
    let node_slots = vec![IdLink::user(whole.target)];
    whole.main.ids[nodetree].links = node_slots.clone();
    whole.main.ids[whole.object].links.push(IdLink::user(material));
    SubDataFixture { whole, material, nodetree, node_slots }
}

pub struct UnusedFixture {
    pub main: Main,
    pub library: IdIndex,
    pub scene: IdIndex,
    pub world: IdIndex,
    pub object: IdIndex,
    pub target: IdIndex,
    pub mesh: IdIndex,
    pub used_ids: HashSet<IdIndex>,
    pub unused_ids: HashSet<IdIndex>,
    pub unused_recursive_ids: HashSet<IdIndex>,
}

pub fn unused_fixture() -> UnusedFixture {
    let mut main = Main::default();
    let mut used_ids = HashSet::new();
    let mut unused_ids = HashSet::new();
    let mut unused_recursive_ids = HashSet::new();

    let mut library_id = Id::new(ID_LI, "IDLibQueryLibrary");
    library_id.type_flags |= IDTYPE_FLAGS_NEVER_UNUSED;
    let library = main.add(library_id);
    used_ids.insert(library);

    let collection = main.add(Id::new(ID_GR, "Master Collection"));
    main.ids[collection].flag |= ID_FLAG_EMBEDDED_DATA;
    let scene = main.add(Id::new(ID_SCE, "IDLibQueryScene"));
    main.ids[collection].embedded_owner = Some(scene);
    used_ids.insert(scene);
    let world = main.add(Id::new(ID_WO, "IDLibQueryWorld"));
    used_ids.insert(world);
    let object = main.add(Id::new(ID_OB, "IDLibQueryObject"));
    used_ids.insert(object);
    let target = main.add(Id::new(ID_OB, "IDLibQueryTarget"));
    used_ids.insert(target);
    let mesh = main.add_in_lib(ID_ME, "IDLibQueryMesh", Some(library));
    used_ids.insert(mesh);
    main.ids[scene].links =
        vec![IdLink::new(collection, cb::EMBEDDED), IdLink::user(world)];
    main.ids[collection].links = vec![
        IdLink::user(object),
        IdLink::user(target),
        IdLink::new(scene, cb::LOOPBACK),
    ];
    main.ids[object].links = vec![IdLink::user(mesh)];

    let me0 = main.add_in_lib(ID_ME, "IDLibQueryMeshUnused", Some(library));
    unused_ids.insert(me0);
    let world0 = main.add(Id::new(ID_WO, "IDLibQueryWorldUnused"));
    unused_ids.insert(world0);

    let mut fake = Id::new(ID_OB, "IDLibQueryObjectUnused");
    fake.flag |= ID_FLAG_FAKEUSER;
    let fake = main.add(fake);
    used_ids.insert(fake);

    let mut li0 = Id::new(ID_LI, "IDLibQueryLibraryUnused");
    li0.type_flags |= IDTYPE_FLAGS_NEVER_UNUSED;
    let li0 = main.add(li0);
    used_ids.insert(li0);

    // Disconnected islands: local, linked, and mixed.
    for (lib1, lib2) in [(None, None), (Some(library), Some(library)), (None, Some(library))] {
        let me1 = main.add_in_lib(ID_ME, "MeshUnused_Island_1", lib2);
        let me2 = main.add_in_lib(ID_ME, "MeshUnused2_Island_1", lib1);
        let world1 = main.add_in_lib(ID_WO, "WorldUnused_Island_1", lib2);
        let ob1 = main.add_in_lib(ID_OB, "ObjectUnused_Island_1", lib1);
        for id in [me1, me2, world1, ob1] {
            unused_recursive_ids.insert(id);
        }
        main.ids[ob1].links =
            vec![IdLink::user(me1), IdLink::user(me1), IdLink::user(me2)];
        main.ids[me2].links = vec![IdLink::user(world1)];
        main.ids[world1].links = vec![IdLink::user(ob1)];
    }

    main.refcount_recompute();
    // Scene and library are held by an ensured-real user upstream.
    main.ids[scene].users += 1;
    main.ids[library].users += 1;
    main.ids[li0].users += 1;
    UnusedFixture {
        main,
        library,
        scene,
        world,
        object,
        target,
        mesh,
        used_ids,
        unused_ids,
        unused_recursive_ids,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reset_users(main: &mut Main) {
        for id in &mut main.ids {
            id.users = 0;
        }
    }

    #[test]
    fn libquery_basic() {
        let mut fx = whole_id_fixture();
        reset_users(&mut fx.main);
        let (scene, object, target, mesh) = (fx.scene, fx.object, fx.target, fx.mesh);
        let mut seen = Vec::new();
        library_foreach_id_link(&mut fx.main, scene, walk::READONLY, &mut |data| {
            if let Some(t) = data.target {
                seen.push(t);
            }
            RET_NOP
        });
        for t in seen {
            fx.main.ids[t].users = 42;
        }
        assert_eq!(fx.main.ids[scene].users, 42);
        assert_eq!(fx.main.ids[object].users, 42);
        assert_eq!(fx.main.ids[target].users, 42);
        assert_eq!(fx.main.ids[mesh].users, 0);
        // Writable walk clears the obdata pointer.
        library_foreach_id_link(&mut fx.main, object, walk::NOP, &mut |data| {
            if data.target == Some(mesh) {
                data.set_target(None);
            }
            RET_NOP
        });
        assert_eq!(fx.main.ids[object].links[0].target, None);
    }

    #[test]
    fn libquery_recursive() {
        let mut fx = subdata_fixture();
        let (scene, object, target, mesh) =
            (fx.whole.scene, fx.whole.object, fx.whole.target, fx.whole.mesh);
        reset_users(&mut fx.whole.main);
        let mut seen = Vec::new();
        library_foreach_id_link(&mut fx.whole.main, scene, walk::RECURSE, &mut |data| {
            if let Some(t) = data.target {
                seen.push(t);
            }
            RET_NOP
        });
        for t in seen {
            fx.whole.main.ids[t].users = 42;
        }
        // Material/nodetree are reached through the object, so every
        // non-embedded ID in the fixture is marked.
        assert_eq!(fx.whole.main.ids[scene].users, 42);
        assert_eq!(fx.whole.main.ids[mesh].users, 42);
        assert_eq!(fx.whole.main.ids[fx.material].users, 42);

        reset_users(&mut fx.whole.main);
        let mut counted: Vec<IdIndex> = Vec::new();
        library_foreach_id_link(&mut fx.whole.main, scene, walk::RECURSE, &mut |data| {
            if data.cb_flag & cb::USER != 0 {
                if let Some(t) = data.target {
                    counted.push(t);
                }
            }
            RET_NOP
        });
        for t in counted {
            fx.whole.main.ids[t].users += 1;
        }
        assert_eq!(fx.whole.main.ids[scene].users, 0);
        assert_eq!(fx.whole.main.ids[object].users, 1);
        // Master collection plus the node ID-property.
        assert_eq!(fx.whole.main.ids[target].users, 2);
        assert_eq!(fx.whole.main.ids[mesh].users, 1);
    }

    #[test]
    fn libquery_subdata() {
        let mut fx = subdata_fixture();
        let (scene, object, target, mesh) =
            (fx.whole.scene, fx.whole.object, fx.whole.target, fx.whole.mesh);
        reset_users(&mut fx.whole.main);
        let slots = fx.node_slots.clone();
        let mut seen = Vec::new();
        library_foreach_subdata_id(fx.material, fx.nodetree, &slots, &mut |data| {
            if let Some(t) = data.target {
                seen.push(t);
            }
            RET_NOP
        });
        for t in seen {
            fx.whole.main.ids[t].users = 42;
        }
        assert_eq!(fx.whole.main.ids[scene].users, 0);
        assert_eq!(fx.whole.main.ids[object].users, 0);
        assert_eq!(fx.whole.main.ids[target].users, 42);
        assert_eq!(fx.whole.main.ids[mesh].users, 0);
    }

    #[test]
    fn libquery_unused_ids_direct() {
        let mut fx = unused_fixture();
        // Detect nothing.
        let mut data = LibQueryUnusedIdsData::default();
        lib_query_unused_ids_tag(&mut fx.main, ID_TAG_DOIT, &mut data);
        assert!(data.num_total.iter().all(|&n| n == 0));
        assert!(fx.main.ids.iter().all(|id| id.tag & ID_TAG_DOIT == 0));

        // Local directly unused.
        data = LibQueryUnusedIdsData { do_local_ids: true, ..Default::default() };
        lib_query_unused_ids_tag(&mut fx.main, ID_TAG_DOIT, &mut data);
        assert!(data.num_linked.iter().all(|&n| n == 0));
        assert_eq!(data.num_local[INDEX_ID_WO], 1);
        assert_eq!(data.num_local[INDEX_ID_NULL], 1);
        assert_eq!(data.num_local[INDEX_ID_NULL], data.num_total[INDEX_ID_NULL]);
        for &id in &fx.unused_ids {
            assert_eq!(fx.main.ids[id].tag & ID_TAG_DOIT != 0, !fx.main.ids[id].is_linked());
        }

        // Linked directly unused.
        data = LibQueryUnusedIdsData { do_linked_ids: true, ..Default::default() };
        lib_query_unused_ids_tag(&mut fx.main, ID_TAG_DOIT, &mut data);
        assert!(data.num_local.iter().all(|&n| n == 0));
        assert_eq!(data.num_linked[INDEX_ID_ME], 1);
        assert_eq!(data.num_linked[INDEX_ID_NULL], 1);
        for &id in &fx.unused_ids {
            assert_eq!(fx.main.ids[id].tag & ID_TAG_DOIT != 0, fx.main.ids[id].is_linked());
        }

        // Both.
        data = LibQueryUnusedIdsData {
            do_local_ids: true,
            do_linked_ids: true,
            ..Default::default()
        };
        lib_query_unused_ids_tag(&mut fx.main, ID_TAG_DOIT, &mut data);
        assert_eq!(data.num_local[INDEX_ID_WO], 1);
        assert_eq!(data.num_linked[INDEX_ID_ME], 1);
        assert_eq!(
            data.num_local[INDEX_ID_NULL] + data.num_linked[INDEX_ID_NULL],
            data.num_total[INDEX_ID_NULL]
        );
        for &id in &fx.unused_ids {
            assert!(fx.main.ids[id].tag & ID_TAG_DOIT != 0);
        }
        for (i, id) in fx.main.ids.iter().enumerate() {
            if !fx.unused_ids.contains(&i) {
                assert_eq!(id.tag & ID_TAG_DOIT, 0, "{}", id.name);
            }
        }
    }

    #[test]
    fn libquery_unused_ids_recursive() {
        let mut fx = unused_fixture();
        let mut data = LibQueryUnusedIdsData { do_recursive: true, ..Default::default() };
        lib_query_unused_ids_tag(&mut fx.main, ID_TAG_DOIT, &mut data);
        assert!(data.num_total.iter().all(|&n| n == 0));

        // Local recursive: mixed island stays used via its linked members.
        data = LibQueryUnusedIdsData {
            do_recursive: true,
            do_local_ids: true,
            ..Default::default()
        };
        lib_query_unused_ids_tag(&mut fx.main, ID_TAG_DOIT, &mut data);
        assert!(data.num_linked.iter().all(|&n| n == 0));
        assert_eq!(data.num_local[INDEX_ID_WO], 2);
        assert_eq!(data.num_local[INDEX_ID_ME], 2);
        assert_eq!(data.num_local[INDEX_ID_OB], 1);
        assert_eq!(data.num_local[INDEX_ID_NULL], 5);

        // Linked recursive.
        data = LibQueryUnusedIdsData {
            do_recursive: true,
            do_linked_ids: true,
            ..Default::default()
        };
        lib_query_unused_ids_tag(&mut fx.main, ID_TAG_DOIT, &mut data);
        assert!(data.num_local.iter().all(|&n| n == 0));
        assert_eq!(data.num_linked[INDEX_ID_WO], 1);
        assert_eq!(data.num_linked[INDEX_ID_ME], 3);
        assert_eq!(data.num_linked[INDEX_ID_OB], 1);
        assert_eq!(data.num_linked[INDEX_ID_NULL], 5);

        // Both recursive: all three islands detected.
        data = LibQueryUnusedIdsData {
            do_recursive: true,
            do_local_ids: true,
            do_linked_ids: true,
            ..Default::default()
        };
        lib_query_unused_ids_tag(&mut fx.main, ID_TAG_DOIT, &mut data);
        assert_eq!(data.num_local[INDEX_ID_WO], 2);
        assert_eq!(data.num_local[INDEX_ID_ME], 3);
        assert_eq!(data.num_local[INDEX_ID_OB], 2);
        assert_eq!(data.num_local[INDEX_ID_NULL], 7);
        assert_eq!(data.num_linked[INDEX_ID_WO], 2);
        assert_eq!(data.num_linked[INDEX_ID_ME], 4);
        assert_eq!(data.num_linked[INDEX_ID_OB], 1);
        assert_eq!(data.num_linked[INDEX_ID_NULL], 7);
        for &id in fx.unused_ids.iter().chain(fx.unused_recursive_ids.iter()) {
            assert!(fx.main.ids[id].tag & ID_TAG_DOIT != 0);
        }
        for (i, id) in fx.main.ids.iter().enumerate() {
            if !fx.unused_ids.contains(&i) && !fx.unused_recursive_ids.contains(&i) {
                assert_eq!(id.tag & ID_TAG_DOIT, 0, "{}", id.name);
            }
        }
    }
}

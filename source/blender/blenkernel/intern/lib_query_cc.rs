// ID-usage querying: walking every ID pointer an ID owns, counting users,
// and detecting unused (orphaned) data-blocks.
//
// Upstream drives per-type `foreach_id` callbacks over raw pointers. Here
// the same algorithms run over an explicit graph: each [`Id`] owns a list
// of [`IdLink`] slots (the pointers its type callback would report), IDs
// are addressed by index, and callbacks may rewrite the slot when the
// walk is not read-only.

use std::collections::{HashMap, HashSet};

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/lib_query.cc";
pub const ORIGINAL_LINES: usize = 1189;
pub const STATUS: &str = "written-partial: per-ID-type foreach_id callbacks, AnimData/IDProperty/node-tree traversal, Main relations cache and UI pointers are represented by explicit IdLink slots rather than real DNA structs; FILTER_ID dependency tables are caller-supplied";

// Constants verified against DNA_ID.h / BKE_lib_query.hh / BKE_idtype.hh.
pub const ID_TAG_EXTERN: i32 = 1 << 0;
pub const ID_TAG_INDIRECT: i32 = 1 << 1;
pub const ID_TAG_EXTRAUSER: i32 = 1 << 4;
pub const ID_TAG_EXTRAUSER_SET: i32 = 1 << 5;
pub const ID_TAG_NO_USER_REFCOUNT: i32 = 1 << 25;
pub const ID_TAG_DOIT: i32 = 1 << 31;
pub const ID_FLAG_FAKEUSER: i32 = 1 << 9;
pub const ID_FLAG_EMBEDDED_DATA: i32 = 1 << 10;
pub const IDTYPE_FLAGS_NEVER_UNUSED: u32 = 1 << 6;
pub const IMA_SRC_VIEWER: i32 = 5;

/// Callback flags (`LibraryForeachIDCallbackFlag`).
pub mod cb {
    pub const NOP: u32 = 0;
    pub const NEVER_NULL: u32 = 1 << 0;
    pub const NEVER_SELF: u32 = 1 << 1;
    pub const INDIRECT_USAGE: u32 = 1 << 2;
    pub const DIRECT_WEAK_LINK: u32 = 1 << 3;
    pub const EMBEDDED: u32 = 1 << 4;
    pub const EMBEDDED_NOT_OWNING: u32 = 1 << 5;
    pub const LOOPBACK: u32 = 1 << 6;
    pub const INTERNAL: u32 = 1 << 9;
    pub const READFILE_IGNORE: u32 = 1 << 10;
    pub const WRITEFILE_IGNORE: u32 = 1 << 11;
    pub const USER: u32 = 1 << 12;
    pub const USER_ONE: u32 = 1 << 13;
    pub const OVERRIDE_LIBRARY_REFERENCE: u32 = 1 << 16;
    pub const OVERRIDE_LIBRARY_HIERARCHY_ROOT: u32 = 1 << 17;
    pub const OVERRIDE_LIBRARY_NOT_OVERRIDABLE: u32 = 1 << 18;
    pub const OVERRIDE_LIBRARY_HIERARCHY_DEFAULT: u32 = 1 << 19;
    pub const HASH_IGNORE: u32 = 1 << 20;
}

/// Walk flags (`LibraryForeachIDFlag`).
pub mod walk {
    pub const NOP: u32 = 0;
    pub const READONLY: u32 = 1 << 0;
    pub const RECURSE: u32 = 1 << 1;
    pub const INCLUDE_UI: u32 = 1 << 2;
    pub const IGNORE_EMBEDDED_ID: u32 = 1 << 3;
    pub const NO_ORIG_POINTERS_ACCESS: u32 = 1 << 5;
    pub const IGNORE_MISSING_OWNER_ID: u32 = 1 << 6;
    pub const DO_INTERNAL_RUNTIME_POINTERS: u32 = 1 << 9;
    pub const DO_LIBRARY_POINTER: u32 = 1 << 10;
    pub const DO_DEPRECATED_POINTERS: u32 = 1 << 11;
}

pub const RET_NOP: u32 = 0;
pub const RET_STOP_ITER: u32 = 1 << 0;
pub const RET_STOP_RECURSION: u32 = 1 << 1;

pub const fn id_code(a: u8, b: u8) -> i16 {
    (a as i16) | ((b as i16) << 8)
}
pub const ID_LI: i16 = id_code(b'L', b'I');
pub const ID_OB: i16 = id_code(b'O', b'B');
pub const ID_GR: i16 = id_code(b'G', b'R');
pub const ID_ME: i16 = id_code(b'M', b'E');
pub const ID_MA: i16 = id_code(b'M', b'A');
pub const ID_WO: i16 = id_code(b'W', b'O');
pub const ID_IM: i16 = id_code(b'I', b'M');
pub const ID_SCE: i16 = id_code(b'S', b'C');
pub const ID_SCR: i16 = id_code(b'S', b'R');
pub const ID_NT: i16 = id_code(b'N', b'T');

/// `eID_Index` positions from DNA_ID.h for the types used here.
pub mod index {
    pub const LI: usize = 0;
    pub const NT: usize = 3;
    pub const IM: usize = 8;
    pub const MA: usize = 11;
    pub const WO: usize = 13;
    pub const ME: usize = 19;
    pub const OB: usize = 34;
    pub const GR: usize = 35;
    pub const SCE: usize = 40;
    pub const SCR: usize = 41;
    pub const NULL: usize = 44;
    pub const MAX: usize = NULL + 1;
}

pub fn idcode_to_index(code: i16) -> usize {
    match code {
        ID_LI => index::LI,
        ID_NT => index::NT,
        ID_IM => index::IM,
        ID_MA => index::MA,
        ID_WO => index::WO,
        ID_ME => index::ME,
        ID_OB => index::OB,
        ID_GR => index::GR,
        ID_SCE => index::SCE,
        ID_SCR => index::SCR,
        _ => index::NULL,
    }
}

// ---------------------------------------------------------------- graph ---

pub type IdIndex = usize;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LinkKind {
    TypeData,
    IdProperty { overridable: bool },
    AnimData,
    OverrideReference,
    OverrideHierarchyRoot,
    OverrideSubitem,
    Library,
    InternalNew,
    InternalOrig,
    Ui,
}

/// One ID pointer slot inside an ID.
#[derive(Clone, Debug, PartialEq)]
pub struct IdLink {
    pub target: Option<IdIndex>,
    pub cb_flag: u32,
    pub kind: LinkKind,
}

impl IdLink {
    pub fn new(target: Option<IdIndex>, cb_flag: u32) -> Self {
        Self { target, cb_flag, kind: LinkKind::TypeData }
    }
    pub fn user(target: IdIndex) -> Self {
        Self::new(Some(target), cb::USER)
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
    pub links: Vec<IdLink>,
    pub has_properties: bool,
    pub has_system_properties: bool,
    pub has_animdata: bool,
    pub has_node_tree: bool,
    pub is_override_real: bool,
    pub image_source: i32,
    pub type_flags: u32,
    pub dependencies_filter: u64,
    pub newid: Option<IdIndex>,
    pub orig_id: Option<IdIndex>,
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
            links: Vec::new(),
            has_properties: false,
            has_system_properties: false,
            has_animdata: false,
            has_node_tree: false,
            is_override_real: false,
            image_source: 0,
            // Scene and Library ID types carry IDTYPE_FLAGS_NEVER_UNUSED
            // upstream (scene.cc / library.cc), making them enforced-used
            // roots for recursive unused-ID detection.
            type_flags: if code == ID_SCE || code == ID_LI {
                IDTYPE_FLAGS_NEVER_UNUSED
            } else {
                0
            },
            dependencies_filter: u64::MAX,
            newid: None,
            orig_id: None,
            embedded_owner: None,
        }
    }
    pub fn is_linked(&self) -> bool {
        self.lib.is_some()
    }
    pub fn is_embedded(&self) -> bool {
        self.flag & ID_FLAG_EMBEDDED_DATA != 0
    }
    pub fn fake_users(&self) -> i32 {
        i32::from(self.flag & ID_FLAG_FAKEUSER != 0)
    }
}

#[derive(Clone, Debug, Default)]
pub struct Main {
    pub ids: Vec<Id>,
}

impl Main {
    pub fn add(&mut self, id: Id) -> IdIndex {
        self.ids.push(id);
        self.ids.len() - 1
    }
}

// ----------------------------------------------------------------- walk ---

pub struct CallbackData<'a> {
    pub owner_id: IdIndex,
    pub self_id: IdIndex,
    pub target: Option<IdIndex>,
    pub cb_flag: u32,
    pub kind: LinkKind,
    replacement: &'a mut Option<Option<IdIndex>>,
}

impl CallbackData<'_> {
    pub fn set_target(&mut self, new: Option<IdIndex>) {
        *self.replacement = Some(new);
    }
}

struct WalkState {
    flag: u32,
    cb_flag: u32,
    cb_flag_clear: u32,
    stopped: bool,
    handled: HashSet<IdIndex>,
    todo: Vec<IdIndex>,
}

/// Slots reported for `id`, in upstream order: library, internal, then the
/// ID's own slots (override / properties / animdata / type data / UI).
fn reported_links(main: &Main, id: IdIndex, flag: u32) -> Vec<(usize, IdLink)> {
    let owner = &main.ids[id];
    let mut out = Vec::new();
    if flag & walk::DO_LIBRARY_POINTER != 0 {
        out.push((usize::MAX, IdLink {
            target: owner.lib,
            cb_flag: cb::NEVER_SELF,
            kind: LinkKind::Library,
        }));
    }
    if flag & walk::DO_INTERNAL_RUNTIME_POINTERS != 0 {
        out.push((usize::MAX - 1, IdLink {
            target: owner.newid,
            cb_flag: cb::INTERNAL,
            kind: LinkKind::InternalNew,
        }));
        out.push((usize::MAX - 2, IdLink {
            target: owner.orig_id,
            cb_flag: cb::INTERNAL,
            kind: LinkKind::InternalOrig,
        }));
    }
    for (i, link) in owner.links.iter().enumerate() {
        if link.kind != LinkKind::Ui || flag & walk::INCLUDE_UI != 0 {
            out.push((i, link.clone()));
        }
    }
    out
}

fn apply_replacement(main: &mut Main, id: IdIndex, slot: usize, kind: LinkKind, new: Option<IdIndex>) {
    match kind {
        LinkKind::Library => main.ids[id].lib = new,
        LinkKind::InternalNew => main.ids[id].newid = new,
        LinkKind::InternalOrig => main.ids[id].orig_id = new,
        _ if slot < main.ids[id].links.len() => main.ids[id].links[slot].target = new,
        _ => {}
    }
}

fn process_slot<F: FnMut(&mut CallbackData) -> u32>(
    main: &mut Main,
    state: &mut WalkState,
    owner: IdIndex,
    self_id: IdIndex,
    slot: usize,
    link: &IdLink,
    callback: &mut F,
) {
    if state.stopped {
        return;
    }
    let mut cb_flag = (link.cb_flag | state.cb_flag) & !state.cb_flag_clear;
    if cb_flag & (cb::INTERNAL | cb::LOOPBACK | cb::OVERRIDE_LIBRARY_REFERENCE) != 0 {
        cb_flag |= cb::OVERRIDE_LIBRARY_NOT_OVERRIDABLE;
    }
    if let LinkKind::IdProperty { overridable } = link.kind {
        cb_flag |= cb::USER;
        if !overridable {
            cb_flag |= cb::OVERRIDE_LIBRARY_NOT_OVERRIDABLE;
        }
    }
    let old = link.target;
    let mut replacement: Option<Option<IdIndex>> = None;
    let ret = {
        let mut data = CallbackData {
            owner_id: owner,
            self_id,
            target: old,
            cb_flag,
            kind: link.kind,
            replacement: &mut replacement,
        };
        callback(&mut data)
    };
    if state.flag & walk::READONLY != 0 {
        debug_assert!(replacement.is_none() || replacement == Some(old));
    } else {
        debug_assert!(ret & (RET_STOP_ITER | RET_STOP_RECURSION) == 0);
        if let Some(new) = replacement {
            apply_replacement(main, self_id, slot, link.kind, new);
        }
    }
    if let Some(target) = old {
        if state.flag & walk::RECURSE != 0
            && ret & RET_STOP_RECURSION == 0
            && state.handled.insert(target)
        {
            state.todo.push(target);
        }
    }
    if ret & RET_STOP_ITER != 0 {
        state.stopped = true;
    }
}

/// Walk one ID; with RECURSE, everything it reaches, each ID once.
/// Returns false when the callback stopped iteration.
pub fn library_foreach_id_link<F: FnMut(&mut CallbackData) -> u32>(
    main: &mut Main,
    root: IdIndex,
    mut flag: u32,
    callback: &mut F,
) -> bool {
    debug_assert!((flag & (walk::NO_ORIG_POINTERS_ACCESS | walk::RECURSE))
        != (walk::NO_ORIG_POINTERS_ACCESS | walk::RECURSE));
    if flag & walk::NO_ORIG_POINTERS_ACCESS != 0 {
        flag |= walk::IGNORE_MISSING_OWNER_ID;
    }
    let mut state = WalkState {
        flag,
        cb_flag: 0,
        cb_flag_clear: 0,
        stopped: false,
        handled: HashSet::new(),
        todo: Vec::new(),
    };
    if flag & walk::RECURSE != 0 {
        state.flag |= walk::READONLY;
        state.flag &= !walk::DO_INTERNAL_RUNTIME_POINTERS;
        state.handled.insert(root);
    }
    let mut current = Some(root);
    while let Some(id) = current {
        let owner = if main.ids[id].is_embedded() {
            if state.flag & walk::IGNORE_MISSING_OWNER_ID != 0 {
                id
            } else {
                main.ids[id].embedded_owner.unwrap_or(id)
            }
        } else {
            id
        };
        state.cb_flag = if main.ids[id].is_linked() { cb::INDIRECT_USAGE } else { cb::NOP };
        state.cb_flag_clear = if main.ids[id].tag & ID_TAG_NO_USER_REFCOUNT != 0 {
            cb::USER | cb::USER_ONE
        } else {
            cb::NOP
        };
        for (slot, link) in reported_links(main, id, state.flag) {
            let embedded = link.cb_flag & cb::EMBEDDED != 0;
            process_slot(main, &mut state, owner, id, slot, &link, callback);
            if state.stopped {
                return false;
            }
            if embedded {
                if let Some(emb) = link.target {
                    if state.flag & walk::IGNORE_EMBEDDED_ID != 0 {
                        // contents skipped
                    } else if state.flag & walk::RECURSE != 0 {
                        if state.handled.insert(emb) {
                            state.todo.push(emb);
                        }
                    } else {
                        // Inline descent, inheriting generic flags.
                        for (s2, l2) in reported_links(main, emb, state.flag) {
                            process_slot(main, &mut state, owner, emb, s2, &l2, callback);
                            if state.stopped {
                                return false;
                            }
                        }
                    }
                }
            }
        }
        current = if state.flag & walk::RECURSE != 0 { state.todo.pop() } else { None };
    }
    true
}

/// Walk explicit sub-data slots (a node, a modifier, ...); read-only use.
pub fn library_foreach_subdata_id<F: FnMut(&mut CallbackData) -> u32>(
    main: &mut Main,
    owner: IdIndex,
    self_id: IdIndex,
    slots: &[IdLink],
    flag: u32,
    callback: &mut F,
) {
    debug_assert!(flag & (walk::RECURSE | walk::DO_INTERNAL_RUNTIME_POINTERS
        | walk::DO_LIBRARY_POINTER | walk::INCLUDE_UI) == 0);
    let mut state = WalkState {
        flag,
        cb_flag: if main.ids[self_id].is_linked() { cb::INDIRECT_USAGE } else { cb::NOP },
        cb_flag_clear: 0,
        stopped: false,
        handled: HashSet::new(),
        todo: Vec::new(),
    };
    for link in slots {
        process_slot(main, &mut state, owner, self_id, usize::MAX - 3, link, callback);
        if state.stopped {
            break;
        }
    }
}

pub fn id_us_ensure_real(id: &mut Id) {
    if id.tag & ID_TAG_EXTRAUSER_SET == 0 {
        id.tag |= ID_TAG_EXTRAUSER | ID_TAG_EXTRAUSER_SET;
        id.users += 1;
    }
}

/// Adjust user counts when a link is retargeted.
pub fn library_update_id_link_user(
    main: &mut Main,
    dst: Option<IdIndex>,
    src: Option<IdIndex>,
    cb_flag: u32,
) {
    if cb_flag & cb::USER != 0 {
        if let Some(s) = src {
            main.ids[s].users -= 1;
        }
        if let Some(d) = dst {
            main.ids[d].users += 1;
        }
    } else if cb_flag & cb::USER_ONE != 0 {
        if let Some(d) = dst {
            id_us_ensure_real(&mut main.ids[d]);
        }
    }
}

// ------------------------------------------------------------- can-use ----

pub const FILTER_ID_ALL: u64 = u64::MAX;

pub fn library_id_can_use_filter_id(main: &Main, owner: IdIndex, include_ui: bool) -> u64 {
    let id = &main.ids[owner];
    if id.has_properties || id.has_system_properties {
        return FILTER_ID_ALL;
    }
    if include_ui && id.code == ID_SCR {
        return FILTER_ID_ALL;
    }
    if id.has_node_tree || id.has_animdata || id.is_override_real {
        return FILTER_ID_ALL;
    }
    id.dependencies_filter
}

pub fn idcode_to_filter(code: i16) -> u64 {
    1u64 << idcode_to_index(code).min(63)
}

pub fn library_id_can_use_idtype(main: &Main, owner: IdIndex, used_code: i16) -> bool {
    library_id_can_use_filter_id(main, owner, false) & idcode_to_filter(used_code) != 0
}

// ---------------------------------------------------------- user counts ---

#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub struct UserCounts {
    pub direct: i32,
    pub indirect: i32,
}

fn count_uses_in(main: &mut Main, user: IdIndex, used: IdIndex, counts: &mut UserCounts) {
    library_foreach_id_link(main, user, walk::READONLY, &mut |data| {
        if data.cb_flag & cb::LOOPBACK == 0 && data.target == Some(used) {
            if data.cb_flag & cb::INDIRECT_USAGE != 0 {
                counts.indirect += 1;
            } else {
                counts.direct += 1;
            }
        }
        RET_NOP
    });
}

pub fn library_id_use_id(main: &mut Main, user: IdIndex, used: IdIndex) -> i32 {
    let mut counts = UserCounts::default();
    count_uses_in(main, user, used, &mut counts);
    counts.direct + counts.indirect
}

fn library_id_is_used(main: &mut Main, used: IdIndex, check_linked: bool) -> bool {
    let used_code = main.ids[used].code;
    let mut counts = UserCounts::default();
    for user in 0..main.ids.len() {
        if user == used || !library_id_can_use_idtype(main, user, used_code) {
            continue;
        }
        count_uses_in(main, user, used, &mut counts);
        if (if check_linked { counts.indirect } else { counts.direct }) != 0 {
            return true;
        }
    }
    false
}

pub fn library_id_is_locally_used(main: &mut Main, used: IdIndex) -> bool {
    library_id_is_used(main, used, false)
}
pub fn library_id_is_indirectly_used(main: &mut Main, used: IdIndex) -> bool {
    library_id_is_used(main, used, true)
}

/// `(used_by_local, used_by_linked)`, stopping once both are known.
pub fn library_id_test_usages(main: &mut Main, used: IdIndex) -> (bool, bool) {
    let used_code = main.ids[used].code;
    let mut counts = UserCounts::default();
    for user in 0..main.ids.len() {
        if user == used || !library_id_can_use_idtype(main, user, used_code) {
            continue;
        }
        count_uses_in(main, user, used, &mut counts);
        if counts.direct != 0 && counts.indirect != 0 {
            break;
        }
    }
    (counts.direct != 0, counts.indirect != 0)
}

// --------------------------------------------------------------- unused ---

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Status {
    Unknown,
    Used,
    Unused,
}

#[derive(Clone, Debug)]
pub struct LibQueryUnusedIdsData {
    pub do_local_ids: bool,
    pub do_linked_ids: bool,
    pub do_recursive: bool,
    pub num_total: [i32; index::MAX],
    pub num_local: [i32; index::MAX],
    pub num_linked: [i32; index::MAX],
}

impl Default for LibQueryUnusedIdsData {
    fn default() -> Self {
        Self {
            do_local_ids: false,
            do_linked_ids: false,
            do_recursive: false,
            num_total: [0; index::MAX],
            num_local: [0; index::MAX],
            num_linked: [0; index::MAX],
        }
    }
}

struct UnusedIds<'a> {
    id_tag: i32,
    do_local: bool,
    do_linked: bool,
    do_recursive: bool,
    filter: Option<&'a dyn Fn(&Id) -> bool>,
    status: HashMap<IdIndex, Status>,
}

impl UnusedIds<'_> {
    fn set_status(&mut self, main: &Main, id: IdIndex, mut status: Status) {
        if main.ids[id].is_embedded()
            || self.status.get(&id).copied().unwrap_or(Status::Unknown) == status
        {
            return;
        }
        if status == Status::Unused {
            if let Some(filter) = self.filter {
                if !filter(&main.ids[id]) {
                    status = Status::Used;
                }
            }
        }
        self.status.insert(id, status);
    }
    fn get_status(&self, id: IdIndex) -> Status {
        self.status.get(&id).copied().unwrap_or(Status::Unknown)
    }
    fn tag_ids(&self, main: &mut Main, params: &mut LibQueryUnusedIdsData) {
        for i in 0..main.ids.len() {
            if self.get_status(i) == Status::Unused {
                main.ids[i].tag |= self.id_tag;
                let ti = idcode_to_index(main.ids[i].code);
                params.num_total[index::NULL] += 1;
                params.num_total[ti] += 1;
                let bucket = if main.ids[i].is_linked() {
                    &mut params.num_linked
                } else {
                    &mut params.num_local
                };
                bucket[index::NULL] += 1;
                bucket[ti] += 1;
            } else {
                main.ids[i].tag &= !self.id_tag;
            }
        }
    }
}

fn id_is_enforced_used(main: &Main, id: IdIndex, data: &UnusedIds) -> bool {
    let item = &main.ids[id];
    if (!data.do_linked && item.is_linked()) || (!data.do_local && !item.is_linked()) {
        return true;
    }
    if item.fake_users() > 0 {
        return true;
    }
    if item.code == ID_IM && item.image_source == IMA_SRC_VIEWER {
        return true;
    }
    item.type_flags & IDTYPE_FLAGS_NEVER_UNUSED != 0
}

/// Linked objects referenced by a used ID count as used even through
/// non-refcounting slots.
fn id_is_used_dependency_exception(main: &Main, id: IdIndex) -> bool {
    main.ids[id].code == ID_OB && main.ids[id].is_linked()
}

fn find_used_dependencies(main: &mut Main, root: IdIndex, data: &mut UnusedIds, required: u32) {
    let exceptions: HashSet<IdIndex> = (0..main.ids.len())
        .filter(|&i| id_is_used_dependency_exception(main, i))
        .collect();
    let mut todo = vec![root];
    while let Some(current) = todo.pop() {
        let mut found = Vec::new();
        library_foreach_id_link(main, current, walk::READONLY, &mut |cb_data| {
            let ignored = cb::LOOPBACK | cb::EMBEDDED | cb::EMBEDDED_NOT_OWNING;
            if cb_data.cb_flag & ignored == 0 {
                if let Some(to) = cb_data.target {
                    if to != cb_data.owner_id
                        && data.get_status(to) != Status::Used
                        && (cb_data.cb_flag & required != 0 || exceptions.contains(&to))
                    {
                        found.push(to);
                    }
                }
            }
            RET_NOP
        });
        for to in found {
            if data.get_status(to) != Status::Used {
                data.set_status(main, to, Status::Used);
                todo.push(to);
            }
        }
    }
}

fn unused_ids_tag_inner(main: &mut Main, data: &mut UnusedIds, params: &mut LibQueryUnusedIdsData) {
    if data.do_recursive {
        for i in 0..main.ids.len() {
            let status = if id_is_enforced_used(main, i, data) {
                Status::Used
            } else if main.ids[i].users == 0 {
                Status::Unused
            } else {
                Status::Unknown
            };
            data.set_status(main, i, status);
        }
        // Pre-mark unknown as unused, then promote dependencies of used
        // IDs; this catches disconnected islands with positive refcounts.
        for i in 0..main.ids.len() {
            if data.get_status(i) != Status::Used {
                data.set_status(main, i, Status::Unused);
            }
        }
        for i in 0..main.ids.len() {
            if data.get_status(i) == Status::Used {
                find_used_dependencies(main, i, data, cb::USER | cb::USER_ONE);
            }
        }
    } else {
        for i in 0..main.ids.len() {
            let status = if id_is_enforced_used(main, i, data) || main.ids[i].users != 0 {
                Status::Used
            } else {
                Status::Unused
            };
            data.set_status(main, i, status);
        }
        for i in 0..main.ids.len() {
            if data.get_status(i) == Status::Used {
                find_used_dependencies(main, i, data, cb::NOP);
            }
        }
    }
    data.tag_ids(main, params);
}

pub fn lib_query_unused_ids_tag(
    main: &mut Main,
    tag: i32,
    params: &mut LibQueryUnusedIdsData,
    filter: Option<&dyn Fn(&Id) -> bool>,
) {
    debug_assert!(tag != 0);
    params.num_total = [0; index::MAX];
    params.num_local = [0; index::MAX];
    params.num_linked = [0; index::MAX];
    let mut data = UnusedIds {
        id_tag: tag,
        do_local: params.do_local_ids,
        do_linked: params.do_linked_ids,
        do_recursive: params.do_recursive,
        filter,
        status: HashMap::new(),
    };
    unused_ids_tag_inner(main, &mut data, params);
}

/// Predictive amounts for each category, tagging nothing (tag 0).
pub fn lib_query_unused_ids_amounts(
    main: &mut Main,
    params: &mut LibQueryUnusedIdsData,
    filter: Option<&dyn Fn(&Id) -> bool>,
) {
    let (want_local, want_linked, recursive) =
        (params.do_local_ids, params.do_linked_ids, params.do_recursive);
    let mut first = LibQueryUnusedIdsData {
        do_local_ids: true,
        do_linked_ids: want_local && want_linked,
        do_recursive: recursive,
        ..Default::default()
    };
    run_amounts_pass(main, &mut first, filter);
    params.num_local = first.num_local;
    if want_local && want_linked {
        params.num_linked = first.num_linked;
        params.num_total = first.num_total;
        return;
    }
    let mut second = LibQueryUnusedIdsData {
        do_local_ids: want_local,
        do_linked_ids: true,
        do_recursive: recursive,
        ..Default::default()
    };
    run_amounts_pass(main, &mut second, filter);
    params.num_linked = second.num_linked;
    params.num_total = if !want_local && want_linked {
        second.num_total
    } else if want_local {
        first.num_total
    } else {
        [0; index::MAX]
    };
}

fn run_amounts_pass(
    main: &mut Main,
    params: &mut LibQueryUnusedIdsData,
    filter: Option<&dyn Fn(&Id) -> bool>,
) {
    let mut data = UnusedIds {
        id_tag: 0,
        do_local: params.do_local_ids,
        do_linked: params.do_linked_ids,
        do_recursive: params.do_recursive,
        filter,
        status: HashMap::new(),
    };
    unused_ids_tag_inner(main, &mut data, params);
}

// ------------------------------------------------- indirect linked data ---

fn clear_doit_from_used(main: &mut Main, only_linked_sources: bool) -> bool {
    let mut changed = false;
    for i in 0..main.ids.len() {
        if main.ids[i].tag & ID_TAG_DOIT != 0
            || (only_linked_sources && !main.ids[i].is_linked())
        {
            continue;
        }
        let mut targets = Vec::new();
        library_foreach_id_link(main, i, walk::READONLY, &mut |data| {
            if data.cb_flag & cb::LOOPBACK == 0 {
                if let Some(t) = data.target {
                    targets.push(t);
                }
            }
            RET_NOP
        });
        for t in targets {
            if main.ids[t].tag & ID_TAG_DOIT != 0 {
                main.ids[t].tag &= !ID_TAG_DOIT;
                changed = true;
            }
        }
    }
    changed
}

/// Tag indirectly linked IDs unreachable from used data with ID_TAG_DOIT.
pub fn library_unused_linked_data_set_tag(main: &mut Main, do_init_tag: bool) {
    if do_init_tag {
        for id in &mut main.ids {
            if id.is_linked() && id.tag & ID_TAG_INDIRECT != 0 {
                id.tag |= ID_TAG_DOIT;
            } else {
                id.tag &= !ID_TAG_DOIT;
            }
        }
    }
    while clear_doit_from_used(main, false) {}
}

pub fn library_indirectly_used_data_tag_clear(main: &mut Main) {
    while clear_doit_from_used(main, true) {}
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scene_graph() -> (Main, IdIndex, IdIndex, IdIndex, IdIndex) {
        let mut main = Main::default();
        let mesh = main.add(Id::new(ID_ME, "Mesh"));
        let object = main.add(Id::new(ID_OB, "Object"));
        let target = main.add(Id::new(ID_OB, "Target"));
        let collection = main.add(Id::new(ID_GR, "Master"));
        main.ids[collection].flag |= ID_FLAG_EMBEDDED_DATA;
        let scene = main.add(Id::new(ID_SCE, "Scene"));
        main.ids[collection].embedded_owner = Some(scene);
        main.ids[collection].links = vec![
            IdLink::user(object),
            IdLink::user(target),
            IdLink::new(Some(scene), cb::LOOPBACK),
        ];
        main.ids[scene].links = vec![IdLink::new(Some(collection), cb::EMBEDDED | cb::USER)];
        main.ids[object].links = vec![IdLink::new(Some(mesh), cb::USER | cb::NEVER_NULL)];
        (main, scene, object, target, mesh)
    }

    #[test]
    fn basic_walk_sees_embedded_contents_not_obdata() {
        let (mut main, scene, object, target, mesh) = scene_graph();
        let mut seen = Vec::new();
        library_foreach_id_link(&mut main, scene, walk::READONLY, &mut |d| {
            if let Some(t) = d.target {
                seen.push(t);
            }
            RET_NOP
        });
        assert!(seen.contains(&scene) && seen.contains(&object) && seen.contains(&target));
        assert!(!seen.contains(&mesh));
    }

    #[test]
    fn recursive_walk_reaches_obdata() {
        let (mut main, scene, object, _target, mesh) = scene_graph();
        let mut owners = Vec::new();
        let mut targets = Vec::new();
        library_foreach_id_link(&mut main, scene, walk::RECURSE, &mut |d| {
            owners.push(d.self_id);
            if let Some(t) = d.target {
                targets.push(t);
            }
            RET_NOP
        });
        // Mesh is reached as the object's obdata target; it owns no ID
        // pointers itself, so it can never appear as a walk owner/self.
        assert!(owners.contains(&scene) && owners.contains(&object));
        assert!(targets.contains(&mesh));
    }

    #[test]
    fn writable_walk_can_clear_a_pointer() {
        let (mut main, _s, object, _t, mesh) = scene_graph();
        library_foreach_id_link(&mut main, object, walk::NOP, &mut |d| {
            if d.target == Some(mesh) {
                d.set_target(None);
            }
            RET_NOP
        });
        assert_eq!(main.ids[object].links[0].target, None);
    }

    #[test]
    fn stop_iteration() {
        let (mut main, scene, ..) = scene_graph();
        let mut count = 0;
        let done = library_foreach_id_link(&mut main, scene, walk::RECURSE, &mut |_| {
            count += 1;
            RET_STOP_ITER
        });
        assert!(!done && count == 1);
    }

    #[test]
    fn user_counting_direct_vs_indirect() {
        let mut main = Main::default();
        let lib = main.add(Id::new(ID_LI, "Lib"));
        let mut m = Id::new(ID_ME, "LinkedMesh");
        m.lib = Some(lib);
        let mesh = main.add(m);
        let object = main.add(Id::new(ID_OB, "Object"));
        main.ids[object].links = vec![IdLink::user(mesh), IdLink::user(mesh)];
        let mut lo = Id::new(ID_OB, "LinkedObject");
        lo.lib = Some(lib);
        let linked_object = main.add(lo);
        main.ids[linked_object].links = vec![IdLink::user(mesh)];
        assert_eq!(library_id_use_id(&mut main, object, mesh), 2);
        assert!(library_id_is_locally_used(&mut main, mesh));
        assert!(library_id_is_indirectly_used(&mut main, mesh));
        assert_eq!(library_id_test_usages(&mut main, mesh), (true, true));
    }

    #[test]
    fn unused_direct_and_recursive_island() {
        let mut main = Main::default();
        let scene = main.add(Id::new(ID_SCE, "Scene"));
        main.ids[scene].users = 1;
        let orphan = main.add(Id::new(ID_WO, "OrphanWorld"));
        let a = main.add(Id::new(ID_ME, "A"));
        let b = main.add(Id::new(ID_ME, "B"));
        main.ids[a].links = vec![IdLink::user(b)];
        main.ids[b].links = vec![IdLink::user(a)];
        main.ids[a].users = 1;
        main.ids[b].users = 1;
        let mut params = LibQueryUnusedIdsData { do_local_ids: true, ..Default::default() };
        lib_query_unused_ids_tag(&mut main, ID_TAG_DOIT, &mut params, None);
        assert_eq!(params.num_local[index::NULL], 1);
        assert!(main.ids[orphan].tag & ID_TAG_DOIT != 0);
        assert!(main.ids[a].tag & ID_TAG_DOIT == 0);
        params = LibQueryUnusedIdsData {
            do_local_ids: true,
            do_recursive: true,
            ..Default::default()
        };
        lib_query_unused_ids_tag(&mut main, ID_TAG_DOIT, &mut params, None);
        assert_eq!(params.num_local[index::NULL], 3);
        assert!(main.ids[a].tag & ID_TAG_DOIT != 0);
    }

    #[test]
    fn fake_user_and_never_unused_are_enforced_used() {
        let mut main = Main::default();
        let mut fake = Id::new(ID_OB, "Fake");
        fake.flag |= ID_FLAG_FAKEUSER;
        let fake = main.add(fake);
        let mut lib = Id::new(ID_LI, "Lib");
        lib.type_flags |= IDTYPE_FLAGS_NEVER_UNUSED;
        let lib = main.add(lib);
        let mut params = LibQueryUnusedIdsData {
            do_local_ids: true,
            do_recursive: true,
            ..Default::default()
        };
        lib_query_unused_ids_tag(&mut main, ID_TAG_DOIT, &mut params, None);
        assert_eq!(params.num_total[index::NULL], 0);
        assert!(main.ids[fake].tag & ID_TAG_DOIT == 0);
        assert!(main.ids[lib].tag & ID_TAG_DOIT == 0);
    }

    #[test]
    fn unused_linked_archipelago_tagging() {
        let mut main = Main::default();
        let lib = main.add(Id::new(ID_LI, "Lib"));
        let mut used = Id::new(ID_ME, "Used");
        used.lib = Some(lib);
        used.tag = ID_TAG_EXTERN;
        let used = main.add(used);
        let mut island = Id::new(ID_ME, "Island");
        island.lib = Some(lib);
        island.tag = ID_TAG_INDIRECT;
        let island = main.add(island);
        let object = main.add(Id::new(ID_OB, "Object"));
        main.ids[object].links = vec![IdLink::user(used)];
        library_unused_linked_data_set_tag(&mut main, true);
        assert!(main.ids[island].tag & ID_TAG_DOIT != 0);
        assert!(main.ids[used].tag & ID_TAG_DOIT == 0);
    }
}

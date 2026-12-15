// ID remapping: replacing every usage of an old ID with a new one (or
// null), honouring never-null, indirect, override-reference and
// edit-mode exceptions, and keeping user counts and link tags coherent.
//
// Self-contained graph model: IDs are indices, each ID lists its pointer
// slots with callback flags. Depsgraph tagging, collection/object
// post-processing and editor callbacks are recorded as events in
// [`RemapReport`] instead of calling those subsystems.

use std::collections::{HashMap, HashSet};

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/lib_remap.cc";
pub const ORIGINAL_LINES: usize = 952;
pub const STATUS: &str = "written-partial: depsgraph relation rebuild/tagging, collection/object/mball/multires/curve/modifier/material post-processing, node-tree user updates, editor/notifier callbacks and Main locking are recorded as report events; per-type foreach_id slots are explicit graph links";

// Constants verified against BKE_lib_remap.hh, BKE_lib_query.hh, DNA_ID.h.
pub mod remap_flag {
    pub const SKIP_INDIRECT_USAGE: u32 = 1 << 0;
    pub const SKIP_NEVER_NULL_USAGE: u32 = 1 << 1;
    pub const STORE_NEVER_NULL_USAGE: u32 = 1 << 2;
    pub const FORCE_NEVER_NULL_USAGE: u32 = 1 << 3;
    pub const SKIP_OVERRIDE_LIBRARY: u32 = 1 << 4;
    pub const FORCE_INTERNAL_RUNTIME_POINTERS: u32 = 1 << 5;
    pub const FORCE_UI_POINTERS: u32 = 1 << 6;
    pub const FORCE_OBDATA_IN_EDITMODE: u32 = 1 << 7;
    pub const DO_LIBRARY_POINTERS: u32 = 1 << 8;
    pub const ALLOW_IDTYPE_MISMATCH: u32 = 1 << 9;
    pub const SKIP_USER_CLEAR: u32 = 1 << 16;
    pub const FORCE_USER_REFCOUNT: u32 = 1 << 17;
    pub const SKIP_USER_REFCOUNT: u32 = 1 << 18;
    pub const SKIP_UPDATE_TAGGING: u32 = 1 << 19;
    pub const NO_ORIG_POINTERS_ACCESS: u32 = 1 << 20;
}

pub mod cb {
    pub const NEVER_NULL: u32 = 1 << 0;
    pub const NEVER_SELF: u32 = 1 << 1;
    pub const INDIRECT_USAGE: u32 = 1 << 2;
    pub const EMBEDDED: u32 = 1 << 4;
    pub const EMBEDDED_NOT_OWNING: u32 = 1 << 5;
    pub const LOOPBACK: u32 = 1 << 6;
    pub const INTERNAL: u32 = 1 << 9;
    pub const USER: u32 = 1 << 12;
    pub const USER_ONE: u32 = 1 << 13;
    pub const OVERRIDE_LIBRARY_REFERENCE: u32 = 1 << 16;
}

pub const ID_TAG_EXTERN: i32 = 1 << 0;
pub const ID_TAG_INDIRECT: i32 = 1 << 1;
pub const ID_TAG_EXTRAUSER: i32 = 1 << 4;
pub const ID_TAG_EXTRAUSER_SET: i32 = 1 << 5;
pub const ID_TAG_NEW: i32 = 1 << 12;
pub const ID_TAG_NO_MAIN: i32 = 1 << 21;
pub const ID_FLAG_FAKEUSER: i32 = 1 << 9;
pub const ID_FLAG_EMBEDDED_DATA: i32 = 1 << 10;
pub const ID_FLAG_INDIRECT_WEAK_LINK: i32 = 1 << 11;

// ID_Runtime_Remap.status bits.
pub const ID_REMAP_IS_LINKED_DIRECT: u8 = 1 << 0;
pub const ID_REMAP_IS_USER_ONE_SKIPPED: u8 = 1 << 1;

pub const fn id_code(a: u8, b: u8) -> i16 {
    (a as i16) | ((b as i16) << 8)
}
pub const ID_OB: i16 = id_code(b'O', b'B');
pub const ID_GR: i16 = id_code(b'G', b'R');
pub const ID_SCE: i16 = id_code(b'S', b'C');
pub const ID_ME: i16 = id_code(b'M', b'E');
pub const ID_AR: i16 = id_code(b'A', b'R');
pub const ID_NT: i16 = id_code(b'N', b'T');

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RemapType {
    Remap,
    Cleanup,
}

pub type IdIndex = usize;

#[derive(Clone, Debug, PartialEq)]
pub struct IdLink {
    pub target: Option<IdIndex>,
    pub cb_flag: u32,
    /// This slot is the owner's object-data pointer.
    pub is_obdata: bool,
    pub is_ui: bool,
}

impl IdLink {
    pub fn new(target: Option<IdIndex>, cb_flag: u32) -> Self {
        Self { target, cb_flag, is_obdata: false, is_ui: false }
    }
    pub fn user(target: IdIndex) -> Self {
        Self::new(Some(target), cb::USER)
    }
    pub fn obdata(target: IdIndex) -> Self {
        Self { target: Some(target), cb_flag: cb::USER | cb::NEVER_NULL, is_obdata: true, is_ui: false }
    }
}

#[derive(Clone, Debug, Default)]
pub struct RemapRuntime {
    pub skipped_indirect: i32,
    pub skipped_direct: i32,
    pub skipped_refcounted: i32,
    pub status: u8,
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
    pub newid: Option<IdIndex>,
    pub embedded_owner: Option<IdIndex>,
    /// Object in edit mode (obdata must not be remapped by default).
    pub in_editmode: bool,
    pub is_armature_object: bool,
    pub has_pose: bool,
    pub pose_recalc: bool,
    pub remap: RemapRuntime,
    /// FILTER_ID mask of types this ID can reference (optimisation gate).
    pub can_use_filter: u64,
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
            newid: None,
            embedded_owner: None,
            in_editmode: false,
            is_armature_object: false,
            has_pose: false,
            pose_recalc: false,
            remap: RemapRuntime::default(),
            can_use_filter: u64::MAX,
        }
    }
    pub fn is_linked(&self) -> bool {
        self.lib.is_some()
    }
    pub fn is_embedded(&self) -> bool {
        self.flag & ID_FLAG_EMBEDDED_DATA != 0
    }
}

#[derive(Clone, Debug, Default)]
pub struct Main {
    pub ids: Vec<Id>,
    pub locked: bool,
}

impl Main {
    pub fn add(&mut self, id: Id) -> IdIndex {
        self.ids.push(id);
        self.ids.len() - 1
    }
}

/// old -> new mappings plus the never-null owner set.
#[derive(Clone, Debug, Default)]
pub struct IdRemapper {
    map: HashMap<IdIndex, Option<IdIndex>>,
    order: Vec<IdIndex>,
    never_null_users: HashSet<IdIndex>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MappingResult {
    SourceUnavailable,
    SourceNotMappable,
    SourceRemapped,
    SourceUnassigned,
}

impl IdRemapper {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn add(&mut self, old: IdIndex, new: Option<IdIndex>) {
        if !self.map.contains_key(&old) {
            self.order.push(old);
        }
        self.map.insert(old, new);
    }
    pub fn clear(&mut self) {
        self.map.clear();
        self.order.clear();
    }
    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }
    pub fn get(&self, old: IdIndex) -> Option<Option<IdIndex>> {
        self.map.get(&old).copied()
    }
    pub fn pairs(&self) -> Vec<(IdIndex, Option<IdIndex>)> {
        self.order.iter().map(|&o| (o, self.map[&o])).collect()
    }
    pub fn never_null_users(&self) -> &HashSet<IdIndex> {
        &self.never_null_users
    }
    pub fn never_null_users_add(&mut self, owner: IdIndex) {
        self.never_null_users.insert(owner);
    }
    /// Would applying the mapping to a slot owned by `self_id` change it?
    /// `unmap_when_self`: NEVER_SELF slots become null instead of self.
    pub fn mapping_result(
        &self,
        source: IdIndex,
        unmap_when_self: bool,
        self_id: Option<IdIndex>,
    ) -> MappingResult {
        match self.map.get(&source) {
            None => MappingResult::SourceUnavailable,
            Some(None) => MappingResult::SourceUnassigned,
            Some(Some(new)) => {
                if *new == source {
                    if unmap_when_self && self_id == Some(source) {
                        MappingResult::SourceUnassigned
                    } else {
                        MappingResult::SourceNotMappable
                    }
                } else if unmap_when_self && Some(*new) == self_id {
                    MappingResult::SourceUnassigned
                } else {
                    MappingResult::SourceRemapped
                }
            }
        }
    }
    pub fn apply(
        &self,
        slot: &mut Option<IdIndex>,
        unmap_when_self: bool,
        self_id: Option<IdIndex>,
    ) -> MappingResult {
        let Some(source) = *slot else {
            return MappingResult::SourceUnavailable;
        };
        let result = self.mapping_result(source, unmap_when_self, self_id);
        match result {
            MappingResult::SourceRemapped => *slot = self.map[&source],
            MappingResult::SourceUnassigned => *slot = None,
            _ => {}
        }
        result
    }
    pub fn contains_mappings_for_any(&self, main: &Main, filter: u64) -> bool {
        if filter == u64::MAX {
            return !self.map.is_empty();
        }
        self.order.iter().any(|&old| {
            let _ = main;
            filter & (1u64 << type_index(main.ids[old].code)) != 0
        })
    }
}

fn type_index(code: i16) -> u32 {
    match code {
        ID_OB => 34,
        ID_GR => 35,
        ID_SCE => 40,
        ID_ME => 19,
        ID_AR => 18,
        ID_NT => 3,
        _ => 44,
    }
}

/// Side effects upstream would perform in other subsystems.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RemapReport {
    pub deg_relations_tagged: bool,
    pub deg_tagged_ids: Vec<IdIndex>,
    pub nodetree_tagged: Vec<IdIndex>,
    pub object_postprocess: Vec<Option<IdIndex>>,
    pub collection_postprocess: Vec<Option<IdIndex>>,
    pub obdata_relink: Vec<(IdIndex, IdIndex)>,
    pub free_notifier: Vec<IdIndex>,
    pub editor_remap_called: bool,
    pub errors: Vec<String>,
}

fn id_us_ensure_real(id: &mut Id) {
    if id.tag & ID_TAG_EXTRAUSER_SET == 0 {
        id.tag |= ID_TAG_EXTRAUSER | ID_TAG_EXTRAUSER_SET;
        id.users += 1;
    }
}

fn id_us_clear_real(id: &mut Id) {
    if id.tag & ID_TAG_EXTRAUSER_SET != 0 {
        id.tag &= !(ID_TAG_EXTRAUSER | ID_TAG_EXTRAUSER_SET);
        id.users -= 1;
    }
}

/// Armature pose pointers must be dropped before the armature is swapped.
fn preprocess(main: &mut Main, owner: IdIndex, remap_type: RemapType, remapper: &IdRemapper) {
    let item = &main.ids[owner];
    if item.code != ID_OB || !item.is_armature_object || !item.has_pose {
        return;
    }
    let obdata = item.links.iter().find(|l| l.is_obdata).and_then(|l| l.target);
    let hit = match remap_type {
        RemapType::Cleanup => true,
        RemapType::Remap => obdata.is_some_and(|d| {
            remapper.mapping_result(d, false, None) == MappingResult::SourceRemapped
        }),
    };
    if hit {
        main.ids[owner].pose_recalc = true;
    }
}

struct SlotOutcome {
    report_deg: bool,
}

/// Core per-slot decision, mirroring the upstream callback.
#[allow(clippy::too_many_arguments)]
fn remap_slot(
    main: &mut Main,
    owner: IdIndex,
    self_id: IdIndex,
    slot_index: usize,
    remap_type: RemapType,
    remapper: &mut IdRemapper,
    flags: u32,
    report: &mut RemapReport,
) -> SlotOutcome {
    let link = main.ids[self_id].links[slot_index].clone();
    let mut outcome = SlotOutcome { report_deg: false };
    if link.cb_flag & cb::EMBEDDED != 0 {
        return outcome; // embedded IDs themselves are never remapped
    }
    let Some(old_id) = link.target else { return outcome };
    // Loop-back from an embedded ID to its owner is structural, not usage.
    if main.ids[self_id].is_embedded()
        && link.cb_flag & cb::LOOPBACK != 0
        && Some(old_id) == main.ids[self_id].embedded_owner
    {
        return outcome;
    }
    if link.is_ui && flags & remap_flag::FORCE_UI_POINTERS == 0 {
        return outcome;
    }
    if link.cb_flag & cb::INTERNAL != 0
        && flags & remap_flag::FORCE_INTERNAL_RUNTIME_POINTERS == 0
    {
        return outcome;
    }

    // Cleanup mode: every slot of the owner is unassigned, one rule at a time.
    // Owned (not a borrowed alias) so `remapper` stays mutably available
    // for `never_null_users_add` below.
    let cleanup_remapper = (remap_type == RemapType::Cleanup).then(|| {
        let mut cleanup = IdRemapper::new();
        cleanup.add(old_id, None);
        cleanup
    });
    let unmap_when_self = link.cb_flag & cb::NEVER_SELF != 0;
    let expected = match &cleanup_remapper {
        Some(cleanup) => cleanup.mapping_result(old_id, unmap_when_self, Some(self_id)),
        None => remapper.mapping_result(old_id, unmap_when_self, Some(self_id)),
    };
    if matches!(expected, MappingResult::SourceUnavailable | MappingResult::SourceNotMappable) {
        return outcome;
    }

    let is_reference = link.cb_flag & cb::OVERRIDE_LIBRARY_REFERENCE != 0;
    let is_indirect = link.cb_flag & cb::INDIRECT_USAGE != 0
        || (main.ids[owner].is_linked() && main.ids[owner].lib != main.ids[old_id].lib)
        || (main.ids[owner].is_linked() && link.cb_flag & cb::INDIRECT_USAGE != 0);
    let owner_is_object = main.ids[owner].code == ID_OB;
    let is_obj_editmode = owner_is_object
        && main.ids[owner].in_editmode
        && flags & remap_flag::FORCE_OBDATA_IN_EDITMODE == 0;
    let violates_never_null = link.cb_flag & cb::NEVER_NULL != 0
        && expected == MappingResult::SourceUnassigned
        && flags & remap_flag::FORCE_NEVER_NULL_USAGE == 0;

    if flags & remap_flag::STORE_NEVER_NULL_USAGE != 0
        && link.cb_flag & cb::NEVER_NULL != 0
        && expected == MappingResult::SourceUnassigned
    {
        remapper.never_null_users_add(owner);
    }

    let skip = (violates_never_null && flags & remap_flag::SKIP_NEVER_NULL_USAGE != 0)
        || (is_obj_editmode && link.is_obdata && expected == MappingResult::SourceRemapped)
        || (flags & remap_flag::SKIP_INDIRECT_USAGE != 0 && is_indirect)
        || (is_reference && flags & remap_flag::SKIP_OVERRIDE_LIBRARY != 0);

    if skip {
        let runtime = &mut main.ids[old_id].remap;
        if is_indirect {
            runtime.skipped_indirect += 1;
        } else {
            runtime.skipped_direct += 1;
        }
        if link.cb_flag & cb::USER != 0 {
            runtime.skipped_refcounted += 1;
        } else if link.cb_flag & cb::USER_ONE != 0 {
            runtime.status |= ID_REMAP_IS_USER_ONE_SKIPPED;
        }
        return outcome;
    }

    // Apply (unless never-null violation keeps the pointer but still
    // drops the user count, matching upstream's in-between state).
    let new_id = if violates_never_null {
        None
    } else {
        let mut slot = main.ids[self_id].links[slot_index].target;
        match &cleanup_remapper {
            Some(cleanup) => cleanup.apply(&mut slot, unmap_when_self, Some(self_id)),
            None => remapper.apply(&mut slot, unmap_when_self, Some(self_id)),
        };
        main.ids[self_id].links[slot_index].target = slot;
        if flags & remap_flag::SKIP_UPDATE_TAGGING == 0 {
            outcome.report_deg = true;
            if main.ids[self_id].code == ID_NT {
                report.nodetree_tagged.push(self_id);
            }
        }
        slot
    };
    if !is_indirect {
        if let Some(n) = new_id {
            main.ids[n].remap.status |= ID_REMAP_IS_LINKED_DIRECT;
        }
    }
    if flags & remap_flag::SKIP_USER_REFCOUNT != 0 {
        return outcome;
    }
    let force = flags & remap_flag::FORCE_USER_REFCOUNT != 0;
    if link.cb_flag & cb::USER != 0 {
        if force || main.ids[old_id].tag & ID_TAG_NO_MAIN == 0 {
            main.ids[old_id].users -= 1;
        }
        if let Some(n) = new_id {
            if force || main.ids[n].tag & ID_TAG_NO_MAIN == 0 {
                main.ids[n].users += 1;
            }
        }
    } else if link.cb_flag & cb::USER_ONE != 0 {
        if let Some(n) = new_id {
            id_us_ensure_real(&mut main.ids[n]);
        }
    }
    outcome
}

fn remap_owner_slots(
    main: &mut Main,
    owner: IdIndex,
    remap_type: RemapType,
    remapper: &mut IdRemapper,
    flags: u32,
    report: &mut RemapReport,
) {
    preprocess(main, owner, remap_type, remapper);
    // Embedded IDs owned by `owner` report their slots under the owner.
    let mut self_ids = vec![owner];
    for (i, id) in main.ids.iter().enumerate() {
        if id.is_embedded() && id.embedded_owner == Some(owner) {
            self_ids.push(i);
        }
    }
    for self_id in self_ids {
        for slot in 0..main.ids[self_id].links.len() {
            let outcome =
                remap_slot(main, owner, self_id, slot, remap_type, remapper, flags, report);
            if outcome.report_deg {
                report.deg_tagged_ids.push(self_id);
                if self_id != owner {
                    report.deg_tagged_ids.push(owner);
                }
            }
        }
    }
    // Library pointers only when explicitly requested.
    if flags & remap_flag::DO_LIBRARY_POINTERS != 0 && remap_type == RemapType::Remap {
        if let Some(lib) = main.ids[owner].lib {
            let mut slot = Some(lib);
            remapper.apply(&mut slot, false, Some(owner));
            main.ids[owner].lib = slot;
        }
    }
}

fn update_tags(main: &mut Main, old: IdIndex, new: Option<IdIndex>, flags: u32) {
    if flags & remap_flag::SKIP_USER_CLEAR == 0 {
        if main.ids[old].flag & ID_FLAG_FAKEUSER != 0 {
            if let Some(n) = new {
                main.ids[old].flag &= !ID_FLAG_FAKEUSER;
                main.ids[n].flag |= ID_FLAG_FAKEUSER;
            }
        }
        id_us_clear_real(&mut main.ids[old]);
    }
    if let Some(n) = new {
        if main.ids[n].tag & ID_TAG_INDIRECT != 0
            && main.ids[n].remap.status & ID_REMAP_IS_LINKED_DIRECT != 0
        {
            main.ids[n].tag &= !ID_TAG_INDIRECT;
            main.ids[n].flag &= !ID_FLAG_INDIRECT_WEAK_LINK;
            main.ids[n].tag |= ID_TAG_EXTERN;
        }
    }
}

fn reset_status(main: &mut Main, old: IdIndex, new: Option<IdIndex>) {
    main.ids[old].remap = RemapRuntime::default();
    if let Some(n) = new {
        main.ids[n].remap = RemapRuntime::default();
    }
}

/// The data part: rewrite slots in one ID, or in all of Main when `only`
/// is `None`.
fn remap_data(
    main: &mut Main,
    only: Option<IdIndex>,
    remap_type: RemapType,
    remapper: &mut IdRemapper,
    flags: u32,
    report: &mut RemapReport,
) {
    for (old, new) in remapper.pairs() {
        reset_status(main, old, new);
    }
    match only {
        Some(id) => {
            let owner = if main.ids[id].is_embedded() {
                main.ids[id].embedded_owner.unwrap_or(id)
            } else {
                id
            };
            remap_owner_slots(main, owner, remap_type, remapper, flags, report);
        }
        None => {
            for owner in 0..main.ids.len() {
                if main.ids[owner].is_embedded() {
                    continue;
                }
                if remap_type == RemapType::Remap
                    && !remapper.contains_mappings_for_any(main, main.ids[owner].can_use_filter)
                {
                    continue;
                }
                remap_owner_slots(main, owner, remap_type, remapper, flags, report);
            }
        }
    }
    for (old, new) in remapper.pairs() {
        update_tags(main, old, new, flags);
    }
}

fn postprocess_pair(
    main: &mut Main,
    old: IdIndex,
    new: Option<IdIndex>,
    flags: u32,
    report: &mut RemapReport,
) {
    if Some(old) == new {
        return;
    }
    debug_assert!(new.is_none()
        || flags & remap_flag::ALLOW_IDTYPE_MISMATCH != 0
        || main.ids[old].code == main.ids[new.unwrap()].code);
    report.free_notifier.push(old);
    if flags & remap_flag::SKIP_USER_CLEAR == 0
        && main.ids[old].tag & ID_TAG_EXTRAUSER_SET != 0
        && main.ids[old].remap.status & ID_REMAP_IS_USER_ONE_SKIPPED == 0
    {
        id_us_clear_real(&mut main.ids[old]);
    }
    let skipped_refcounted = main.ids[old].remap.skipped_refcounted;
    if main.ids[old].users - skipped_refcounted < 0 {
        report.errors.push(format!(
            "wrong user count remapping {} ({} - {})",
            main.ids[old].name, main.ids[old].users, skipped_refcounted
        ));
    }
    if main.ids[old].remap.skipped_direct == 0
        && main.ids[old].is_linked()
        && main.ids[old].tag & ID_TAG_EXTERN != 0
    {
        main.ids[old].tag &= !ID_TAG_EXTERN;
        main.ids[old].tag |= ID_TAG_INDIRECT;
    }
    match main.ids[old].code {
        ID_OB => report.object_postprocess.push(Some(old)),
        ID_GR => report.collection_postprocess.push(Some(old)),
        ID_ME => {
            if let Some(n) = new {
                for (i, id) in main.ids.iter().enumerate() {
                    if id.code == ID_OB {
                        report.obdata_relink.push((i, n));
                    }
                }
            }
        }
        _ => {}
    }
    report.deg_relations_tagged = true;
    main.ids[old].remap = RemapRuntime::default();
}

/// Remap with Main already locked by the caller.
pub fn libblock_remap_multiple_locked(
    main: &mut Main,
    remapper: &mut IdRemapper,
    flags: u32,
) -> RemapReport {
    let mut report = RemapReport::default();
    if remapper.is_empty() {
        return report;
    }
    remap_data(main, None, RemapType::Remap, remapper, flags, &mut report);
    for (old, new) in remapper.pairs() {
        postprocess_pair(main, old, new, flags, &mut report);
    }
    report.editor_remap_called = true;
    report.deg_relations_tagged = true;
    report
}

/// Raw remap: no refcount or tagging side effects.
pub fn libblock_remap_multiple_raw(
    main: &mut Main,
    remapper: &mut IdRemapper,
    flags: u32,
) -> RemapReport {
    let mut report = RemapReport::default();
    if remapper.is_empty() {
        return report;
    }
    remap_data(
        main,
        None,
        RemapType::Remap,
        remapper,
        flags | remap_flag::SKIP_USER_REFCOUNT | remap_flag::SKIP_UPDATE_TAGGING,
        &mut report,
    );
    report
}

pub fn libblock_remap(
    main: &mut Main,
    old: IdIndex,
    new: Option<IdIndex>,
    flags: u32,
) -> RemapReport {
    main.locked = true;
    let mut remapper = IdRemapper::new();
    remapper.add(old, new);
    let report = libblock_remap_multiple_locked(main, &mut remapper, flags);
    main.locked = false;
    report
}

pub fn libblock_remap_multiple(
    main: &mut Main,
    remapper: &mut IdRemapper,
    flags: u32,
) -> RemapReport {
    main.locked = true;
    let report = libblock_remap_multiple_locked(main, remapper, flags);
    main.locked = false;
    report
}

pub fn libblock_unlink(main: &mut Main, id: IdIndex, skip_indirect: bool) -> RemapReport {
    let flags = if skip_indirect { remap_flag::SKIP_INDIRECT_USAGE } else { 0 };
    libblock_remap(main, id, None, flags)
}

/// Relink only inside the given IDs (cleanup when `remap_type` is Cleanup
/// and the remapper is empty).
pub fn libblock_relink_multiple(
    main: &mut Main,
    ids: &[IdIndex],
    remap_type: RemapType,
    remapper: &mut IdRemapper,
    flags: u32,
) -> RemapReport {
    debug_assert!(remap_type == RemapType::Remap || remapper.is_empty());
    let mut report = RemapReport::default();
    for &id in ids {
        remap_data(main, Some(id), remap_type, remapper, flags, &mut report);
    }
    match remap_type {
        RemapType::Remap => {
            for &id in ids {
                for (old, new) in remapper.pairs() {
                    match main.ids[id].code {
                        ID_SCE | ID_GR => match main.ids[old].code {
                            ID_OB => report.object_postprocess.push(Some(old)),
                            ID_GR => report.collection_postprocess.push(Some(id)),
                            _ => {}
                        },
                        ID_OB => {
                            if let Some(n) = new {
                                report.obdata_relink.push((id, n));
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
        RemapType::Cleanup => {
            let mut object_done = false;
            for &id in ids {
                if matches!(main.ids[id].code, ID_SCE | ID_GR) {
                    if !object_done {
                        report.object_postprocess.push(None);
                        object_done = true;
                    }
                    report.collection_postprocess.push(Some(id));
                }
            }
        }
    }
    report.deg_relations_tagged = true;
    report
}

pub fn libblock_relink_ex(
    main: &mut Main,
    id: IdIndex,
    old: Option<IdIndex>,
    new: Option<IdIndex>,
    flags: u32,
) -> RemapReport {
    let mut remapper = IdRemapper::new();
    let remap_type = match old {
        Some(old_id) => {
            debug_assert!(Some(old_id) != new);
            remapper.add(old_id, new);
            RemapType::Remap
        }
        None => {
            debug_assert!(new.is_none());
            RemapType::Cleanup
        }
    };
    libblock_relink_multiple(main, &[id], remap_type, &mut remapper, flags)
}

fn relink_to_newid_prepare(
    main: &mut Main,
    id: IdIndex,
    ids: &mut Vec<IdIndex>,
    remapper: &mut IdRemapper,
) {
    if main.ids[id].is_linked() || main.ids[id].tag & ID_TAG_NEW == 0 && ids.contains(&id) {
        return;
    }
    main.ids[id].tag &= !ID_TAG_NEW;
    if !ids.contains(&id) {
        ids.push(id);
    }
    let links = main.ids[id].links.clone();
    for link in links {
        if link.cb_flag & (cb::EMBEDDED | cb::OVERRIDE_LIBRARY_REFERENCE) != 0 {
            continue;
        }
        if let Some(mut target) = link.target {
            if let Some(newid) = main.ids[target].newid {
                remapper.add(target, Some(newid));
                target = newid;
            }
            if main.ids[target].tag & ID_TAG_NEW != 0 {
                relink_to_newid_prepare(main, target, ids, remapper);
            }
        }
    }
}

/// Follow `newid` pointers from a freshly copied hierarchy.
pub fn libblock_relink_to_newid(main: &mut Main, id: IdIndex, flags: u32) -> RemapReport {
    let mut report = RemapReport::default();
    if main.ids[id].is_linked() {
        return report;
    }
    let mut ids = Vec::new();
    let mut remapper = IdRemapper::new();
    relink_to_newid_prepare(main, id, &mut ids, &mut remapper);
    let final_flags =
        flags | remap_flag::SKIP_INDIRECT_USAGE | remap_flag::SKIP_OVERRIDE_LIBRARY;
    report = libblock_relink_multiple(main, &ids, RemapType::Remap, &mut remapper, final_flags);
    report
}

#[cfg(test)]
mod tests {
    use super::*;

    fn object_with_mesh() -> (Main, IdIndex, IdIndex) {
        let mut main = Main::default();
        let mesh = main.add(Id::new(ID_ME, "Mesh"));
        main.ids[mesh].users = 1;
        let object = main.add(Id::new(ID_OB, "Object"));
        main.ids[object].links = vec![IdLink::obdata(mesh)];
        (main, object, mesh)
    }

    #[test]
    fn embedded_ids_cannot_be_remapped_or_deleted() {
        let mut main = Main::default();
        let material = main.add(Id::new(id_code(b'M', b'A'), "Material"));
        let tree = main.add(Id::new(ID_NT, "Tree"));
        main.ids[tree].flag |= ID_FLAG_EMBEDDED_DATA;
        main.ids[tree].embedded_owner = Some(material);
        main.ids[material].links =
            vec![IdLink::new(Some(tree), cb::EMBEDDED | cb::USER)];
        let other = main.add(Id::new(ID_NT, "Other"));
        libblock_remap(&mut main, tree, Some(other), 0);
        assert_eq!(main.ids[material].links[0].target, Some(tree));
        libblock_remap(&mut main, tree, None, remap_flag::SKIP_NEVER_NULL_USAGE);
        assert_eq!(main.ids[material].links[0].target, Some(tree));
    }

    #[test]
    fn remap_to_self_clears_never_self_slot() {
        let mut main = Main::default();
        let mesh = main.add(Id::new(ID_ME, "Mesh"));
        let other = main.add(Id::new(ID_ME, "Other"));
        main.ids[mesh].links =
            vec![IdLink::new(Some(other), cb::USER | cb::NEVER_SELF)];
        libblock_remap(&mut main, other, Some(mesh), 0);
        assert_eq!(main.ids[mesh].links[0].target, None);
    }

    #[test]
    fn never_null_violation_drops_users_but_keeps_pointer() {
        let (mut main, object, mesh) = object_with_mesh();
        libblock_remap(&mut main, mesh, None, 0);
        assert_eq!(main.ids[mesh].users, 0);
        assert_eq!(main.ids[object].links[0].target, Some(mesh));
    }

    #[test]
    fn skipping_never_null_keeps_users_and_pointer() {
        let (mut main, object, mesh) = object_with_mesh();
        libblock_remap(&mut main, mesh, None, remap_flag::SKIP_NEVER_NULL_USAGE);
        assert_eq!(main.ids[mesh].users, 1);
        assert_eq!(main.ids[object].links[0].target, Some(mesh));
    }

    #[test]
    fn forcing_never_null_clears_pointer() {
        let (mut main, object, mesh) = object_with_mesh();
        libblock_remap(&mut main, mesh, None, remap_flag::FORCE_NEVER_NULL_USAGE);
        assert_eq!(main.ids[object].links[0].target, None);
    }

    #[test]
    fn never_null_users_stored_only_when_requested_and_unassigned() {
        let (mut main, object, mesh) = object_with_mesh();
        let mut remapper = IdRemapper::new();
        remapper.add(mesh, None);
        libblock_remap_multiple_locked(
            &mut main,
            &mut remapper,
            remap_flag::SKIP_NEVER_NULL_USAGE | remap_flag::STORE_NEVER_NULL_USAGE,
        );
        assert!(remapper.never_null_users().contains(&object));
        assert_eq!(main.ids[object].links[0].target, Some(mesh));

        let (mut main, object, mesh) = object_with_mesh();
        let other = main.add(Id::new(ID_ME, "Other"));
        let mut remapper = IdRemapper::new();
        remapper.add(mesh, Some(other));
        libblock_remap_multiple_locked(
            &mut main,
            &mut remapper,
            remap_flag::SKIP_NEVER_NULL_USAGE | remap_flag::STORE_NEVER_NULL_USAGE,
        );
        assert!(remapper.never_null_users().is_empty());
        assert_eq!(main.ids[object].links[0].target, Some(other));
        assert_eq!(main.ids[mesh].users, 0);
        assert_eq!(main.ids[other].users, 1);
    }

    #[test]
    fn indirect_usage_can_be_skipped() {
        let mut main = Main::default();
        let lib = main.add(Id::new(id_code(b'L', b'I'), "Lib"));
        let mut m = Id::new(ID_ME, "Mesh");
        m.lib = Some(lib);
        m.users = 1;
        let mesh = main.add(m);
        let mut o = Id::new(ID_OB, "LinkedObject");
        o.lib = Some(lib);
        o.links = vec![IdLink::new(
            Some(mesh),
            cb::USER | cb::INDIRECT_USAGE | cb::NEVER_NULL,
        )];
        let object = main.add(o);
        libblock_unlink(&mut main, mesh, true);
        assert_eq!(main.ids[object].links[0].target, Some(mesh));
        assert_eq!(main.ids[mesh].users, 1);
    }

    #[test]
    fn cleanup_relink_clears_all_slots_of_one_id() {
        let (mut main, object, mesh) = object_with_mesh();
        let mut remapper = IdRemapper::new();
        libblock_relink_multiple(
            &mut main,
            &[object],
            RemapType::Cleanup,
            &mut remapper,
            remap_flag::FORCE_NEVER_NULL_USAGE,
        );
        assert_eq!(main.ids[object].links[0].target, None);
        assert_eq!(main.ids[mesh].users, 0);
    }

    #[test]
    fn relink_to_newid_follows_copy_pointers() {
        let mut main = Main::default();
        let mesh = main.add(Id::new(ID_ME, "Mesh"));
        let mesh_copy = main.add(Id::new(ID_ME, "MeshCopy"));
        main.ids[mesh].newid = Some(mesh_copy);
        main.ids[mesh_copy].tag |= ID_TAG_NEW;
        let object = main.add(Id::new(ID_OB, "Object"));
        main.ids[object].tag |= ID_TAG_NEW;
        main.ids[object].links = vec![IdLink::obdata(mesh)];
        libblock_relink_to_newid(&mut main, object, 0);
        assert_eq!(main.ids[object].links[0].target, Some(mesh_copy));
    }
}

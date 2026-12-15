//! Rust mirror of upstream `blendfile_link_append.cc` (commit 7d892b4e):
//! the link/append context and the link, append, pack, liboverride,
//! loose-data instantiation and library-relocate operations built on it.
//!
//! Self-contained model over ID records; a library file is represented by
//! its catalogue of IDs. Omitted (named): `BLO_blendhandle` file reading
//! (catalogues are supplied), DNA-level ID copying/remapping internals,
//! RNA callback execution (recorded as events), and depsgraph updates.
//! The context/item bookkeeping and action decisions are implemented.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str =
    "source/blender/blenkernel/intern/blendfile_link_append.cc";

/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 2590;

/// Conversion status of this file.
pub const STATUS: &str =
    "written-partial: BLO blendhandle reading and DNA ID copy/remap internals omitted";

use std::collections::{HashMap, HashSet};

pub const BLENDFILE_LINK_APPEND_INVALID: i32 = -1;
pub const BLO_EMBEDDED_STARTUP_BLEND: &str = "<startup.blend>";

/// `eBLOLibLinkFlags` bits used here.
pub mod flag {
    pub const FILE_ASSETS_ONLY: i32 = 1 << 0;
    pub const USE_PLACEHOLDERS: i32 = 1 << 16;
    pub const FORCE_INDIRECT: i32 = 1 << 17;
    pub const APPEND_SET_FAKEUSER: i32 = 1 << 19;
    pub const APPEND_RECURSIVE: i32 = 1 << 20;
    pub const APPEND_LOCAL_ID_REUSE: i32 = 1 << 21;
    pub const APPEND_ASSET_DATA_CLEAR: i32 = 1 << 22;
    pub const OBDATA_INSTANCE: i32 = 1 << 24;
    pub const COLLECTION_INSTANCE: i32 = 1 << 25;
    pub const COLLECTION_NO_HIERARCHY_REBUILD: i32 = 1 << 26;
    pub const PACK: i32 = 1 << 27;
    pub const ALLOW_LOCAL_ID_REFERENCES: i32 = 1 << 28;
}

/// Item tags.
pub mod tag {
    pub const INDIRECT: i32 = 1 << 0;
    pub const LIBOVERRIDE_DEPENDENCY: i32 = 1 << 1;
    pub const LIBOVERRIDE_DEPENDENCY_ONLY: i32 = 1 << 2;
}

/// `eBlendfileLinkAppendAction`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LinkAppendAction {
    #[default]
    Unset = 0,
    KeepLinked,
    ReuseLocal,
    MakeLocal,
    CopyLocal,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ProcessStage {
    #[default]
    Init,
    Linking,
    Appending,
    Instantiating,
    Done,
}

/// A data-block record.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Id {
    pub code: String,
    pub name: String,
    /// Library filepath when linked; `None` when local.
    pub library: Option<String>,
    pub dependencies: Vec<IdKey>,
    pub users: i32,
    pub fake_user: bool,
    pub is_packed: bool,
    pub is_liboverride: bool,
    pub is_asset: bool,
    /// Weak reference to the library this local ID was appended from
    /// (enables local-ID reuse on later appends).
    pub weak_reference_library: Option<String>,
    /// Collection membership: names of objects/collections it contains
    /// (for `GR` collections and scene master collections).
    pub members: Vec<String>,
}

impl Id {
    pub fn new(code: &str, name: &str) -> Self {
        Self {
            code: code.to_owned(),
            name: name.to_owned(),
            ..Default::default()
        }
    }
    pub fn key(&self) -> IdKey {
        (self.code.clone(), self.name.clone(), self.library.clone())
    }
    pub fn is_linked(&self) -> bool {
        self.library.is_some()
    }
}

pub type IdKey = (String, String, Option<String>);

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Main {
    pub filepath: String,
    pub ids: Vec<Id>,
}

impl Main {
    pub fn find(&self, key: &IdKey) -> Option<usize> {
        self.ids.iter().position(|id| &id.key() == key)
    }
    pub fn find_local(&self, code: &str, name: &str) -> Option<usize> {
        self.ids
            .iter()
            .position(|id| id.code == code && id.name == name && !id.is_linked())
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ReportList {
    pub reports: Vec<String>,
}

/// ID types that can be linked (`BKE_idtype_idcode_is_linkable`, subset).
pub fn idcode_is_linkable(code: &str) -> bool {
    !matches!(code, "KE" | "WM" | "SR" | "WS" | "LI" | "IP")
}

/// Object-data ID types that can be instantiated as loose data.
pub fn idcode_is_obdata(code: &str) -> bool {
    matches!(
        code,
        "ME" | "CU" | "MB" | "LT" | "CA" | "LA" | "AR" | "GP" | "CV" | "PT" | "VO"
    )
}

/* ------------------------------------------------------------------ */
/* Context.                                                            */

/// One library file in the context, with its catalogue of IDs (the
/// `BlendHandle` contents, supplied by the caller).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ContextLibrary {
    pub path: String,
    pub catalogue: Option<Vec<Id>>,
    pub handle_is_owned: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ContextItem {
    pub name: String,
    pub code: String,
    /// Which context libraries this item should be taken from.
    pub libraries: Vec<bool>,
    pub new_id: Option<IdKey>,
    pub liboverride_id: Option<IdKey>,
    pub action: LinkAppendAction,
    pub tag: i32,
    pub userdata: usize,
}

#[derive(Clone, Debug, Default)]
pub struct LinkAppendContext {
    pub flag: i32,
    pub libraries: Vec<ContextLibrary>,
    pub items: Vec<ContextItem>,
    pub process_stage: ProcessStage,
    pub embedded_blendfile: Option<Vec<u8>>,
    /// New ID key -> item index.
    pub new_id_to_item: HashMap<IdKey, usize>,
    /// Recorded callback events (`BKE_CB_EVT_BLENDIMPORT_PRE/POST`).
    pub events: Vec<&'static str>,
    /// Node trees tagged for RNA regeneration at finalize.
    pub tagged_node_trees: Vec<String>,
}

/// `BKE_blendfile_link_append_context_new`.
pub fn context_new(flag: i32) -> LinkAppendContext {
    LinkAppendContext {
        flag,
        process_stage: ProcessStage::Init,
        ..Default::default()
    }
}

/// `BKE_blendfile_link_append_context_free`: releases owned handles.
pub fn context_free(context: &mut LinkAppendContext) {
    for library in &mut context.libraries {
        if library.handle_is_owned {
            library.catalogue = None;
            library.handle_is_owned = false;
        }
    }
    context.items.clear();
    context.new_id_to_item.clear();
}

/// `BKE_blendfile_link_append_context_flag_set`.
pub fn context_flag_set(context: &mut LinkAppendContext, flag: i32, do_set: bool) {
    if do_set {
        context.flag |= flag;
    } else {
        context.flag &= !flag;
    }
}

/// `BKE_blendfile_link_append_context_embedded_blendfile_set`.
pub fn context_embedded_blendfile_set(context: &mut LinkAppendContext, data: Vec<u8>) {
    debug_assert!(context.embedded_blendfile.is_none());
    context.embedded_blendfile = Some(data);
}

/// `BKE_blendfile_link_append_context_embedded_blendfile_clear`.
pub fn context_embedded_blendfile_clear(context: &mut LinkAppendContext) {
    context.embedded_blendfile = None;
}

/// `BKE_blendfile_link_append_context_library_add`. Ownership of the handle
/// (catalogue) is always taken.
pub fn context_library_add(
    context: &mut LinkAppendContext,
    libname: &str,
    catalogue: Option<Vec<Id>>,
) -> usize {
    debug_assert!(context.items.is_empty());
    debug_assert_eq!(context.process_stage, ProcessStage::Init);
    context.libraries.push(ContextLibrary {
        path: libname.to_owned(),
        catalogue,
        handle_is_owned: true,
    });
    context.libraries.len() - 1
}

/// `link_append_context_library_blohandle_ensure`: open the library through
/// the supplied reader when no catalogue is present yet.
pub fn context_library_handle_ensure<F>(
    context: &mut LinkAppendContext,
    library_index: usize,
    mut reader: F,
) -> bool
where
    F: FnMut(&str, Option<&[u8]>) -> Option<Vec<Id>>,
{
    if context.libraries[library_index].catalogue.is_some() {
        return true;
    }
    let path = context.libraries[library_index].path.clone();
    let embedded = if path == BLO_EMBEDDED_STARTUP_BLEND {
        context.embedded_blendfile.as_deref()
    } else {
        None
    };
    match reader(&path, embedded) {
        Some(catalogue) => {
            context.libraries[library_index].catalogue = Some(catalogue);
            context.libraries[library_index].handle_is_owned = true;
            true
        }
        None => false,
    }
}

/// `link_append_context_library_blohandle_release`.
pub fn context_library_handle_release(context: &mut LinkAppendContext, library_index: usize) {
    let library = &mut context.libraries[library_index];
    if library.handle_is_owned {
        library.catalogue = None;
        library.handle_is_owned = false;
    }
}

/// `BKE_blendfile_link_append_context_item_add`; returns the item index.
pub fn context_item_add(
    context: &mut LinkAppendContext,
    idname: &str,
    code: &str,
    userdata: usize,
) -> usize {
    context.items.push(ContextItem {
        name: idname.to_owned(),
        code: code.to_owned(),
        libraries: vec![false; context.libraries.len()],
        userdata,
        ..Default::default()
    });
    context.items.len() - 1
}

/// `BKE_blendfile_link_append_context_item_library_index_enable`.
pub fn context_item_library_index_enable(
    context: &mut LinkAppendContext,
    item_index: usize,
    library_index: usize,
) {
    debug_assert_eq!(context.process_stage, ProcessStage::Init);
    if let Some(slot) = context.items[item_index].libraries.get_mut(library_index) {
        *slot = true;
    }
}

/// `BKE_blendfile_link_append_context_item_idtypes_from_library_add`: add an
/// item for every linkable ID of the filtered types in a library. Returns
/// the number added, or `BLENDFILE_LINK_APPEND_INVALID`.
pub fn context_item_idtypes_from_library_add<F>(
    context: &mut LinkAppendContext,
    id_types_filter: &HashSet<String>,
    library_index: usize,
    reader: F,
) -> i32
where
    F: FnMut(&str, Option<&[u8]>) -> Option<Vec<Id>>,
{
    debug_assert_eq!(context.process_stage, ProcessStage::Init);
    if !context_library_handle_ensure(context, library_index, reader) {
        return BLENDFILE_LINK_APPEND_INVALID;
    }
    let assets_only = context.flag & flag::FILE_ASSETS_ONLY != 0;
    let catalogue = context.libraries[library_index]
        .catalogue
        .clone()
        .unwrap_or_default();
    let mut count = 0;
    for id in &catalogue {
        if !idcode_is_linkable(&id.code) {
            continue;
        }
        if !id_types_filter.is_empty() && !id_types_filter.contains(&id.code) {
            continue;
        }
        if assets_only && !id.is_asset {
            continue;
        }
        let item = context_item_add(context, &id.name, &id.code, 0);
        context_item_library_index_enable(context, item, library_index);
        count += 1;
    }
    count
}

/// `BKE_blendfile_link_append_context_is_empty`.
pub fn context_is_empty(context: &LinkAppendContext) -> bool {
    context.items.is_empty()
}

/// `BKE_blendfile_link_append_context_item_userdata_get`.
pub fn context_item_userdata_get(context: &LinkAppendContext, item_index: usize) -> usize {
    context.items[item_index].userdata
}

/// `BKE_blendfile_link_append_context_item_newid_get`.
pub fn context_item_newid_get(
    context: &LinkAppendContext,
    item_index: usize,
) -> Option<IdKey> {
    debug_assert_ne!(context.process_stage, ProcessStage::Init);
    context.items[item_index].new_id.clone()
}

/// `BKE_blendfile_link_append_context_item_newid_set`.
pub fn context_item_newid_set(
    context: &mut LinkAppendContext,
    item_index: usize,
    new_id: IdKey,
) {
    debug_assert_ne!(context.process_stage, ProcessStage::Init);
    if let Some(old) = context.items[item_index].new_id.take() {
        context.new_id_to_item.remove(&old);
    }
    context.items[item_index].new_id = Some(new_id.clone());
    context.new_id_to_item.insert(new_id, item_index);
}

/// `BKE_blendfile_link_append_context_item_liboverrideid_get`.
pub fn context_item_liboverrideid_get(
    context: &LinkAppendContext,
    item_index: usize,
) -> Option<IdKey> {
    debug_assert_ne!(context.process_stage, ProcessStage::Init);
    context.items[item_index].liboverride_id.clone()
}

/// `BKE_blendfile_link_append_context_item_idcode_get`.
pub fn context_item_idcode_get(context: &LinkAppendContext, item_index: usize) -> &str {
    &context.items[item_index].code
}

pub mod foreach_flag {
    pub const DO_DIRECT: u32 = 1 << 0;
    pub const DO_INDIRECT: u32 = 1 << 1;
}

/// `BKE_blendfile_link_append_context_item_foreach`.
pub fn context_item_foreach<F>(context: &LinkAppendContext, flag: u32, mut callback: F)
where
    F: FnMut(&ContextItem) -> bool,
{
    for item in &context.items {
        let indirect = item.tag & tag::INDIRECT != 0;
        if flag & foreach_flag::DO_DIRECT == 0 && !indirect {
            continue;
        }
        if flag & foreach_flag::DO_INDIRECT == 0 && indirect {
            continue;
        }
        if !callback(item) {
            break;
        }
    }
}

/// `BKE_blendfile_link_append_context_init_done`.
pub fn context_init_done(context: &mut LinkAppendContext) {
    debug_assert_eq!(context.process_stage, ProcessStage::Init);
    context.events.push("BLENDIMPORT_PRE");
}

/// `BKE_blendfile_link_append_context_finalize`.
pub fn context_finalize(context: &mut LinkAppendContext, main: &Main) {
    debug_assert!(matches!(
        context.process_stage,
        ProcessStage::Linking | ProcessStage::Appending | ProcessStage::Instantiating
    ));
    context.process_stage = ProcessStage::Done;
    // Tag node trees so generated RNA picks up new session UIDs.
    for key in context.new_id_to_item.keys() {
        if key.0 == "NT" && main.find(key).is_some() {
            context.tagged_node_trees.push(key.1.clone());
        }
    }
    context.events.push("BLENDIMPORT_POST");
}

/* ------------------------------------------------------------------ */
/* Linking.                                                            */

fn catalogue_lookup<'a>(catalogue: &'a [Id], code: &str, name: &str) -> Option<&'a Id> {
    catalogue
        .iter()
        .find(|id| id.code == code && id.name == name)
}

/// Link one ID (and, recursively, its dependencies as indirect items) from
/// a library catalogue into `main`. Returns the new ID key.
fn link_id_recursive(
    context: &mut LinkAppendContext,
    main: &mut Main,
    library_index: usize,
    code: &str,
    name: &str,
    indirect: bool,
) -> Option<IdKey> {
    let library_path = context.libraries[library_index].path.clone();
    let key: IdKey = (code.to_owned(), name.to_owned(), Some(library_path.clone()));
    if main.find(&key).is_some() {
        return Some(key);
    }
    let catalogue = context.libraries[library_index].catalogue.clone()?;
    let source = catalogue_lookup(&catalogue, code, name)?.clone();

    let mut linked = source.clone();
    linked.library = Some(library_path);
    // Dependencies in the catalogue are local keys; re-key them as linked
    // from the same library.
    linked.dependencies = source
        .dependencies
        .iter()
        .map(|dep| {
            (
                dep.0.clone(),
                dep.1.clone(),
                dep.2.clone().or_else(|| Some(context.libraries[library_index].path.clone())),
            )
        })
        .collect();
    main.ids.push(linked);

    // Register/find the context item for this ID.
    let item_index = match context
        .items
        .iter()
        .position(|item| item.code == code && item.name == name && item.new_id.is_none())
    {
        Some(index) => index,
        None => {
            let index = context_item_add(context, name, code, 0);
            if indirect {
                context.items[index].tag |= tag::INDIRECT;
            }
            context.items[index].libraries = vec![false; context.libraries.len()];
            index
        }
    };
    if indirect {
        context.items[item_index].tag |= tag::INDIRECT;
    }
    context.items[item_index].new_id = Some(key.clone());
    context.new_id_to_item.insert(key.clone(), item_index);

    for dependency in &source.dependencies {
        if idcode_is_linkable(&dependency.0) {
            link_id_recursive(
                context,
                main,
                library_index,
                &dependency.0,
                &dependency.1,
                true,
            );
        }
    }
    Some(key)
}

/// `BKE_blendfile_link`: link every item from its enabled libraries (first
/// library that provides it wins), then instantiate loose data.
pub fn blendfile_link<F>(
    context: &mut LinkAppendContext,
    main: &mut Main,
    reports: &mut ReportList,
    mut reader: F,
) where
    F: FnMut(&str, Option<&[u8]>) -> Option<Vec<Id>>,
{
    if context.items.is_empty() {
        return;
    }
    context.process_stage = ProcessStage::Linking;
    for library_index in 0..context.libraries.len() {
        let wanted: Vec<usize> = context
            .items
            .iter()
            .enumerate()
            .filter(|(_, item)| {
                item.new_id.is_none()
                    && item.libraries.get(library_index).copied().unwrap_or(false)
            })
            .map(|(index, _)| index)
            .collect();
        if wanted.is_empty() {
            continue;
        }
        if !context_library_handle_ensure(context, library_index, &mut reader) {
            reports
                .reports
                .push(format!("Cannot open library '{}'", context.libraries[library_index].path));
            continue;
        }
        for item_index in wanted {
            let (code, name) = {
                let item = &context.items[item_index];
                (item.code.clone(), item.name.clone())
            };
            if let Some(key) =
                link_id_recursive(context, main, library_index, &code, &name, false)
            {
                // Clear the todo flags so other libraries are not tried.
                for slot in &mut context.items[item_index].libraries {
                    *slot = false;
                }
                context.items[item_index].new_id = Some(key);
            }
        }
    }
    instantiate_loose(context, main);
}

/// `BKE_blendfile_link_pack`: pack newly linked IDs into the current file
/// (archive library), keeping the items for inspection.
pub fn blendfile_link_pack(context: &mut LinkAppendContext, main: &mut Main) {
    debug_assert_eq!(context.flag & flag::ALLOW_LOCAL_ID_REFERENCES, 0);
    let keys: Vec<IdKey> = context.new_id_to_item.keys().cloned().collect();
    for key in keys {
        if let Some(index) = main.find(&key) {
            if main.ids[index].is_linked() && !main.ids[index].is_packed {
                main.ids[index].is_packed = true;
            }
        }
    }
}

/* ------------------------------------------------------------------ */
/* Appending.                                                          */

/// Decide the append action for every item (`blendfile_append_define
/// _actions`): keep linked, reuse local, copy local, or make local.
pub fn append_define_actions(context: &mut LinkAppendContext, main: &Main) {
    let recursive = context.flag & flag::APPEND_RECURSIVE != 0;
    let reuse = context.flag & flag::APPEND_LOCAL_ID_REUSE != 0;
    // Libraries the user explicitly selected from.
    let direct_libraries: HashSet<String> = context
        .items
        .iter()
        .filter(|item| item.tag & tag::INDIRECT == 0)
        .filter_map(|item| item.new_id.as_ref().and_then(|key| key.2.clone()))
        .collect();

    for item in &mut context.items {
        let Some(key) = &item.new_id else {
            continue;
        };
        let Some(index) = main.find(key) else {
            continue;
        };
        let id = &main.ids[index];
        if !id.is_linked() {
            item.action = LinkAppendAction::KeepLinked;
        } else if id.is_packed || item.tag & tag::LIBOVERRIDE_DEPENDENCY_ONLY != 0 {
            item.action = LinkAppendAction::KeepLinked;
        } else if !recursive
            && key
                .2
                .as_ref()
                .is_some_and(|library| !direct_libraries.contains(library))
        {
            // Non-recursive append: dependencies from other libraries stay
            // linked.
            item.action = LinkAppendAction::KeepLinked;
        } else if reuse
            && main.ids.iter().any(|candidate| {
                candidate.code == id.code
                    && candidate.name == id.name
                    && !candidate.is_linked()
                    && candidate.weak_reference_library == id.library
            })
        {
            item.action = LinkAppendAction::ReuseLocal;
        } else if id.is_liboverride {
            // Linked liboverrides are duplicated rather than made local.
            item.action = LinkAppendAction::CopyLocal;
        } else {
            item.action = LinkAppendAction::MakeLocal;
        }
    }

    // A reusable ID whose dependencies cannot all be reused is not reusable
    // either; propagate until stable.
    loop {
        let mut changed = false;
        let actions: HashMap<IdKey, LinkAppendAction> = context
            .items
            .iter()
            .filter_map(|item| item.new_id.clone().map(|key| (key, item.action)))
            .collect();
        for item in &mut context.items {
            if item.action != LinkAppendAction::ReuseLocal {
                continue;
            }
            let Some(key) = &item.new_id else { continue };
            let Some(index) = main.find(key) else { continue };
            let deps_reusable = main.ids[index].dependencies.iter().all(|dep| {
                matches!(
                    actions.get(dep),
                    Some(LinkAppendAction::ReuseLocal | LinkAppendAction::KeepLinked)
                ) || main.find(dep).is_some_and(|i| !main.ids[i].is_linked())
            });
            if !deps_reusable {
                item.action = LinkAppendAction::CopyLocal;
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
}

fn uniquify_name(main: &Main, code: &str, name: &str) -> String {
    if main.find_local(code, name).is_none() {
        return name.to_owned();
    }
    let mut counter = 1;
    loop {
        let candidate = format!("{name}.{counter:03}");
        if main.find_local(code, &candidate).is_none() {
            return candidate;
        }
        counter += 1;
    }
}

/// `BKE_blendfile_append`: link, define actions, then make/copy/reuse local
/// and remap usages accordingly.
pub fn blendfile_append<F>(
    context: &mut LinkAppendContext,
    main: &mut Main,
    reports: &mut ReportList,
    reader: F,
) where
    F: FnMut(&str, Option<&[u8]>) -> Option<Vec<Id>>,
{
    if context.items.is_empty() {
        return;
    }
    blendfile_link(context, main, reports, reader);
    context.process_stage = ProcessStage::Appending;
    append_define_actions(context, main);

    let mut remap: HashMap<IdKey, IdKey> = HashMap::new();
    let mut delete_keys: Vec<IdKey> = Vec::new();

    for item_index in 0..context.items.len() {
        let item = context.items[item_index].clone();
        let Some(key) = item.new_id.clone() else {
            continue;
        };
        let Some(index) = main.find(&key) else {
            continue;
        };
        match item.action {
            LinkAppendAction::KeepLinked | LinkAppendAction::Unset => {}
            LinkAppendAction::MakeLocal => {
                let library = main.ids[index].library.take();
                main.ids[index].weak_reference_library = library;
                if context.flag & flag::APPEND_SET_FAKEUSER != 0 {
                    main.ids[index].fake_user = true;
                }
                let new_key = main.ids[index].key();
                remap.insert(key, new_key.clone());
                context_item_newid_set(context, item_index, new_key);
            }
            LinkAppendAction::CopyLocal => {
                let mut copy = main.ids[index].clone();
                copy.weak_reference_library = copy.library.take();
                copy.name = uniquify_name(main, &copy.code, &copy.name);
                if context.flag & flag::APPEND_SET_FAKEUSER != 0 {
                    copy.fake_user = true;
                }
                let new_key = copy.key();
                main.ids.push(copy);
                remap.insert(key.clone(), new_key.clone());
                delete_keys.push(key);
                context_item_newid_set(context, item_index, new_key);
            }
            LinkAppendAction::ReuseLocal => {
                let local_index = main
                    .ids
                    .iter()
                    .position(|candidate| {
                        candidate.code == key.0
                            && candidate.name == key.1
                            && !candidate.is_linked()
                    })
                    .expect("reuse target checked in define_actions");
                let new_key = main.ids[local_index].key();
                remap.insert(key.clone(), new_key.clone());
                delete_keys.push(key);
                context_item_newid_set(context, item_index, new_key);
            }
        }
    }

    // Remap dependency usages to the local replacements.
    for id in &mut main.ids {
        for dependency in &mut id.dependencies {
            if let Some(mapped) = remap.get(dependency) {
                *dependency = mapped.clone();
            }
        }
    }
    // Delete linked originals that were copied/reused, unless still used.
    let still_used: HashSet<IdKey> = main
        .ids
        .iter()
        .flat_map(|id| id.dependencies.iter().cloned())
        .collect();
    main.ids.retain(|id| {
        !delete_keys.contains(&id.key()) || still_used.contains(&id.key())
    });

    instantiate_loose(context, main);
}

/* ------------------------------------------------------------------ */
/* Liboverride.                                                        */

/// `BKE_blendfile_override`: create a local liboverride for each linked
/// item (first override wins when several exist).
pub fn blendfile_override(context: &mut LinkAppendContext, main: &mut Main, runtime: bool) {
    let _ = runtime;
    for item_index in 0..context.items.len() {
        if context.items[item_index].liboverride_id.is_some() {
            continue;
        }
        let Some(key) = context.items[item_index].new_id.clone() else {
            continue;
        };
        let Some(index) = main.find(&key) else {
            continue;
        };
        if !main.ids[index].is_linked() {
            continue;
        }
        // Existing override of the same data?
        let existing = main.ids.iter().position(|candidate| {
            candidate.is_liboverride
                && candidate.code == key.0
                && candidate.name == key.1
                && !candidate.is_linked()
        });
        let override_key = match existing {
            Some(existing_index) => main.ids[existing_index].key(),
            None => {
                let mut copy = main.ids[index].clone();
                copy.library = None;
                copy.is_liboverride = true;
                copy.dependencies = vec![key.clone()];
                let override_key = copy.key();
                main.ids.push(copy);
                override_key
            }
        };
        context.items[item_index].liboverride_id = Some(override_key);
    }
}

/* ------------------------------------------------------------------ */
/* Loose data instantiation.                                           */

/// `object_in_any_scene`: object is a member of some scene collection.
pub fn object_in_any_scene(main: &Main, object_name: &str) -> bool {
    main.ids.iter().any(|id| {
        (id.code == "SC" || id.code == "GR") && id.members.iter().any(|m| m == object_name)
    })
}

/// Whether a collection is already instantiated by other link/append data.
pub fn is_collection_instantiated(main: &Main, collection_name: &str) -> bool {
    main.ids.iter().any(|id| {
        id.code == "OB"
            && id
                .dependencies
                .iter()
                .any(|dep| dep.0 == "GR" && dep.1 == collection_name)
    })
}

/// `BKE_blendfile_link_append_instantiate_loose`: loose objects/collections
/// are added to the scene master collection; loose object-data gets an
/// object instance when the flag asks for it.
pub fn instantiate_loose(context: &mut LinkAppendContext, main: &mut Main) {
    let previous_stage = context.process_stage;
    context.process_stage = ProcessStage::Instantiating;

    let scene_index = main.ids.iter().position(|id| id.code == "SC");
    let item_keys: Vec<IdKey> = context
        .items
        .iter()
        .filter_map(|item| item.new_id.clone())
        .collect();

    for key in item_keys {
        let Some(index) = main.find(&key) else {
            continue;
        };
        match key.0.as_str() {
            "OB" => {
                if !object_in_any_scene(main, &key.1) {
                    if let Some(scene) = scene_index {
                        if !main.ids[scene].members.contains(&key.1) {
                            main.ids[scene].members.push(key.1.clone());
                        }
                    }
                }
            }
            "GR" => {
                if context.flag & flag::COLLECTION_INSTANCE != 0
                    && !is_collection_instantiated(main, &key.1)
                    && !object_in_any_scene(main, &key.1)
                {
                    // Create a collection-instance object in the scene.
                    let mut instance = Id::new("OB", &key.1);
                    instance.library = key.2.clone();
                    instance.dependencies.push(key.clone());
                    let instance_name = instance.name.clone();
                    main.ids.push(instance);
                    if let Some(scene) = scene_index {
                        main.ids[scene].members.push(instance_name);
                    }
                } else if !object_in_any_scene(main, &key.1) {
                    if let Some(scene) = scene_index {
                        main.ids[scene].members.push(key.1.clone());
                    }
                }
            }
            code if idcode_is_obdata(code) => {
                if context.flag & flag::OBDATA_INSTANCE != 0 {
                    let used_by_object = main.ids.iter().any(|id| {
                        id.code == "OB" && id.dependencies.contains(&key)
                    });
                    if !used_by_object {
                        let mut object = Id::new("OB", &key.1);
                        object.library = key.2.clone();
                        object.dependencies.push(key.clone());
                        let object_name = object.name.clone();
                        main.ids.push(object);
                        if let Some(scene) = scene_index {
                            main.ids[scene].members.push(object_name);
                        }
                    }
                }
            }
            _ => {}
        }
    }
    context.process_stage = previous_stage;
}

/// `BKE_blendfile_link_append_instantiate_loose_from_bmain`: build a
/// minimal context from the given new IDs and instantiate them.
pub fn instantiate_loose_from_bmain(main: &mut Main, new_ids: &[IdKey], flag: i32) {
    let mut context = context_new(flag);
    context.process_stage = ProcessStage::Linking;
    for key in new_ids {
        let item = context_item_add(&mut context, &key.1, &key.0, 0);
        context.items[item].new_id = Some(key.clone());
    }
    instantiate_loose(&mut context, main);
}

/* ------------------------------------------------------------------ */
/* Library relocate.                                                   */

/// `BKE_blendfile_library_relocate`: point every ID linked from
/// `old_library` at `new_library`, remapping dependencies and liboverride
/// references. Returns how many IDs were relocated.
pub fn blendfile_library_relocate(
    main: &mut Main,
    old_library: &str,
    new_library: &str,
) -> usize {
    let mut remap: HashMap<IdKey, IdKey> = HashMap::new();
    for id in &mut main.ids {
        if id.library.as_deref() == Some(old_library) {
            let old_key = id.key();
            id.library = Some(new_library.to_owned());
            remap.insert(old_key, id.key());
        }
        if id.weak_reference_library.as_deref() == Some(old_library) {
            id.weak_reference_library = Some(new_library.to_owned());
        }
    }
    let count = remap.len();
    for id in &mut main.ids {
        for dependency in &mut id.dependencies {
            if let Some(mapped) = remap.get(dependency) {
                *dependency = mapped.clone();
            }
        }
    }
    count
}

/// `BKE_blendfile_id_relocate`: relocate the context items' IDs to a new
/// library path.
pub fn blendfile_id_relocate(
    context: &mut LinkAppendContext,
    main: &mut Main,
    new_library: &str,
) {
    let keys: Vec<IdKey> = context
        .items
        .iter()
        .filter_map(|item| item.new_id.clone())
        .collect();
    let mut remap: HashMap<IdKey, IdKey> = HashMap::new();
    for key in &keys {
        if let Some(index) = main.find(key) {
            if main.ids[index].is_linked() {
                main.ids[index].library = Some(new_library.to_owned());
                remap.insert(key.clone(), main.ids[index].key());
            }
        }
    }
    for id in &mut main.ids {
        for dependency in &mut id.dependencies {
            if let Some(mapped) = remap.get(dependency) {
                *dependency = mapped.clone();
            }
        }
    }
    for item in &mut context.items {
        if let Some(key) = &item.new_id {
            if let Some(mapped) = remap.get(key) {
                item.new_id = Some(mapped.clone());
            }
        }
    }
    context.new_id_to_item = context
        .items
        .iter()
        .enumerate()
        .filter_map(|(index, item)| item.new_id.clone().map(|key| (key, index)))
        .collect();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn catalogue() -> Vec<Id> {
        let mut mesh = Id::new("ME", "Cube");
        mesh.is_asset = true;
        let mut object = Id::new("OB", "Cube");
        object.dependencies.push(("ME".into(), "Cube".into(), None));
        object.is_asset = true;
        vec![mesh, object, Id::new("MA", "Material")]
    }

    fn context_with_object(flag: i32) -> (LinkAppendContext, Main) {
        let mut context = context_new(flag);
        let library = context_library_add(&mut context, "/lib/assets.blend", Some(catalogue()));
        let item = context_item_add(&mut context, "Cube", "OB", 7);
        context_item_library_index_enable(&mut context, item, library);
        context_init_done(&mut context);
        let mut main = Main {
            filepath: "/work/scene.blend".into(),
            ids: vec![Id::new("SC", "Scene")],
        };
        main.ids[0].members = Vec::new();
        (context, main)
    }

    #[test]
    fn link_pulls_dependencies_and_instantiates() {
        let (mut context, mut main) = context_with_object(0);
        let mut reports = ReportList::default();
        blendfile_link(&mut context, &mut main, &mut reports, |_, _| None);
        let object = main
            .ids
            .iter()
            .find(|id| id.code == "OB")
            .expect("linked object");
        assert_eq!(object.library.as_deref(), Some("/lib/assets.blend"));
        assert!(main.ids.iter().any(|id| id.code == "ME" && id.is_linked()));
        // Loose object instantiated into the scene.
        assert!(object_in_any_scene(&main, "Cube"));
        // Dependency registered as indirect item.
        assert!(context
            .items
            .iter()
            .any(|item| item.code == "ME" && item.tag & tag::INDIRECT != 0));
        context_finalize(&mut context, &main);
        assert_eq!(context.process_stage, ProcessStage::Done);
        assert_eq!(context.events, vec!["BLENDIMPORT_PRE", "BLENDIMPORT_POST"]);
    }

    #[test]
    fn append_recursive_makes_local() {
        let (mut context, mut main) = context_with_object(flag::APPEND_RECURSIVE);
        let mut reports = ReportList::default();
        blendfile_append(&mut context, &mut main, &mut reports, |_, _| None);
        let object = main.ids.iter().find(|id| id.code == "OB").unwrap();
        assert!(!object.is_linked());
        assert_eq!(
            object.weak_reference_library.as_deref(),
            Some("/lib/assets.blend")
        );
        let mesh = main.ids.iter().find(|id| id.code == "ME").unwrap();
        assert!(!mesh.is_linked());
        // Dependency remapped to the local mesh.
        assert_eq!(
            object.dependencies[0],
            ("ME".to_owned(), "Cube".to_owned(), None)
        );
    }

    #[test]
    fn append_reuses_existing_local() {
        let (mut context, mut main) =
            context_with_object(flag::APPEND_RECURSIVE | flag::APPEND_LOCAL_ID_REUSE);
        // Previously appended local copies with weak references.
        for code in ["OB", "ME"] {
            let mut local = Id::new(code, "Cube");
            local.weak_reference_library = Some("/lib/assets.blend".into());
            main.ids.push(local);
        }
        let mut reports = ReportList::default();
        blendfile_append(&mut context, &mut main, &mut reports, |_, _| None);
        // No duplicates, no linked leftovers.
        assert_eq!(main.ids.iter().filter(|id| id.code == "OB").count(), 1);
        assert_eq!(main.ids.iter().filter(|id| id.code == "ME").count(), 1);
        assert!(main.ids.iter().all(|id| !id.is_linked()));
    }

    #[test]
    fn override_and_relocate() {
        let (mut context, mut main) = context_with_object(0);
        let mut reports = ReportList::default();
        blendfile_link(&mut context, &mut main, &mut reports, |_, _| None);
        blendfile_override(&mut context, &mut main, false);
        let override_key = context_item_liboverrideid_get(&context, 0).expect("override");
        let override_id = &main.ids[main.find(&override_key).unwrap()];
        assert!(override_id.is_liboverride);
        assert!(!override_id.is_linked());

        let relocated =
            blendfile_library_relocate(&mut main, "/lib/assets.blend", "/new/assets.blend");
        assert_eq!(relocated, 2); // object + mesh
        assert!(main
            .ids
            .iter()
            .filter(|id| id.is_linked())
            .all(|id| id.library.as_deref() == Some("/new/assets.blend")));
    }

    #[test]
    fn idtypes_from_library_add() {
        let mut context = context_new(flag::FILE_ASSETS_ONLY);
        let library = context_library_add(&mut context, "/lib/assets.blend", Some(catalogue()));
        let filter: HashSet<String> = HashSet::new();
        let count = context_item_idtypes_from_library_add(
            &mut context,
            &filter,
            library,
            |_, _| None,
        );
        // Only the two asset IDs, not the material.
        assert_eq!(count, 2);
        assert!(!context_is_empty(&context));
        let mut direct = 0;
        context_item_foreach(
            &context,
            foreach_flag::DO_DIRECT | foreach_flag::DO_INDIRECT,
            |_| {
                direct += 1;
                true
            },
        );
        assert_eq!(direct, 2);
    }
}

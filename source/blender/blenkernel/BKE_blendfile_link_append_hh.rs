//! Rust port of upstream Blender file `source/blender/blenkernel/BKE_blendfile_link_append.hh` (commit 7d892b4e).
//! Link/append data-blocks from other blend-files.
pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/BKE_blendfile_link_append.hh";
pub const ORIGINAL_LINES: u32 = 471;
pub const STATUS: &str = "written-partial: Main reduced to an ID list; linking reads no blend blocks (items resolve against a provided library ID list), liboverride is a flagged copy";

use std::collections::HashSet;
pub const BLENDFILE_LINK_APPEND_INVALID: i32 = -1;
/// Action to perform on an item during append post-processing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(i8)]
pub enum LinkAppendAction {
    #[default]
    Unset = 0,
    KeepLinked = 1,
    ReuseLocal = 2,
    MakeLocal = 3,
    CopyLocal = 4,
}
/// Item tags.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LinkAppendTag(pub i8);
impl LinkAppendTag {
    /// An indirectly linked ID.
    pub const INDIRECT: Self = Self(1 << 0);
    /// Also used as liboverride dependency; never made directly local.
    pub const LIBOVERRIDE_DEPENDENCY: Self = Self(1 << 1);
    /// Only used as liboverride dependency; remains purely linked.
    pub const LIBOVERRIDE_DEPENDENCY_ONLY: Self = Self(1 << 2);
    pub fn contains(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Id {
    pub name: String, // includes two-char type prefix
    pub library_path: String,
    pub is_liboverride: bool,
    pub users: i32,
}
impl Id {
    pub fn id_code(&self) -> i16 {
        let b = self.name.as_bytes();
        if b.len() >= 2 { ((b[0] as i16) << 8) | b[1] as i16 } else { 0 }
    }
    pub fn name_without_prefix(&self) -> &str {
        if self.name.len() >= 2 { &self.name[2..] } else { &self.name }
    }
}
#[derive(Clone, Debug, Default)]
pub struct Main {
    pub filepath: String,
    pub ids: Vec<Id>,
}
#[derive(Clone, Debug, Default)]
pub struct ReportList { pub messages: Vec<String> }
#[derive(Clone, Copy, Debug, Default)]
pub struct LibraryLinkParams {
    pub flag: i32,
    pub do_liboverrides: bool,
    pub set_fake_user: bool,
}
/// One ID to link/append.
#[derive(Clone, Debug, Default)]
pub struct BlendfileLinkAppendContextItem {
    /// Name of the ID, without the two-char ID code.
    pub name: String,
    /// Indices of libraries to try loading this ID from.
    pub libraries: HashSet<usize>,
    pub idcode: i16,
    pub action: LinkAppendAction,
    pub tag: LinkAppendTag,
    /// Newly linked ID name (None until successfully linked).
    pub new_id_name: Option<String>,
    pub source_library_index: Option<usize>,
    pub liboverride_id_name: Option<String>,
    pub reusable_local_id_name: Option<String>,
    pub userdata: usize,
}
#[derive(Clone, Debug, Default)]
pub struct BlendfileLinkAppendContextLibrary {
    /// Absolute .blend file path.
    pub path: String,
    pub handle_is_owned: bool,
    /// IDs available in this library (stand-in for the blend handle).
    pub available_ids: Vec<Id>,
    pub report_messages: Vec<String>,
}
#[derive(Clone, Debug, Default)]
pub struct BlendfileLinkAppendContext {
    pub params: LibraryLinkParams,
    pub flag: i32,
    pub libraries: Vec<BlendfileLinkAppendContextLibrary>,
    pub items: Vec<BlendfileLinkAppendContextItem>,
    pub embedded_blendfile: Option<Vec<u8>>,
    pub init_done: bool,
    pub main: Main,
}
pub fn bke_blendfile_link_append_context_new(params: LibraryLinkParams) -> BlendfileLinkAppendContext {
    BlendfileLinkAppendContext { params, ..Default::default() }
}
pub fn bke_blendfile_link_append_context_free(_context: BlendfileLinkAppendContext) {}
pub fn bke_blendfile_link_append_context_flag_set(
    context: &mut BlendfileLinkAppendContext, flag: i32, set: bool,
) {
    if set { context.flag |= flag; } else { context.flag &= !flag; }
}
pub fn bke_blendfile_link_append_context_embedded_blendfile_set(
    context: &mut BlendfileLinkAppendContext, data: Vec<u8>,
) {
    context.embedded_blendfile = Some(data);
}
pub fn bke_blendfile_link_append_context_embedded_blendfile_clear(
    context: &mut BlendfileLinkAppendContext,
) {
    context.embedded_blendfile = None;
}
/// Add a library; returns its index.
pub fn bke_blendfile_link_append_context_library_add(
    context: &mut BlendfileLinkAppendContext, path: &str, available_ids: Vec<Id>,
) -> usize {
    context.libraries.push(BlendfileLinkAppendContextLibrary {
        path: path.to_owned(), handle_is_owned: true, available_ids,
        report_messages: Vec::new(),
    });
    context.libraries.len() - 1
}
/// Add an item to link/append; returns its index.
pub fn bke_blendfile_link_append_context_item_add(
    context: &mut BlendfileLinkAppendContext, name: &str, idcode: i16,
) -> usize {
    context.items.push(BlendfileLinkAppendContextItem {
        name: name.to_owned(), idcode, ..Default::default()
    });
    context.items.len() - 1
}
/// Add all IDs of the given types from a library as items.
/// Returns the number added, or BLENDFILE_LINK_APPEND_INVALID.
pub fn bke_blendfile_link_append_context_item_idtypes_from_library_add(
    context: &mut BlendfileLinkAppendContext, library_index: usize, idcodes: &[i16],
) -> i32 {
    let Some(library) = context.libraries.get(library_index).cloned() else {
        return BLENDFILE_LINK_APPEND_INVALID;
    };
    let mut added = 0;
    for id in &library.available_ids {
        if idcodes.contains(&id.id_code()) {
            let item = bke_blendfile_link_append_context_item_add(
                context, id.name_without_prefix(), id.id_code());
            context.items[item].libraries.insert(library_index);
            added += 1;
        }
    }
    added
}
pub fn bke_blendfile_link_append_context_item_library_index_enable(
    context: &mut BlendfileLinkAppendContext, item_index: usize, library_index: usize,
) {
    if let Some(item) = context.items.get_mut(item_index) {
        item.libraries.insert(library_index);
    }
}
pub fn bke_blendfile_link_append_context_is_empty(context: &BlendfileLinkAppendContext) -> bool {
    context.items.is_empty()
}
pub fn bke_blendfile_link_append_context_item_userdata_get(
    context: &BlendfileLinkAppendContext, item_index: usize,
) -> usize {
    context.items.get(item_index).map(|item| item.userdata).unwrap_or(0)
}
pub fn bke_blendfile_link_append_context_item_newid_get(
    context: &BlendfileLinkAppendContext, item_index: usize,
) -> Option<&str> {
    context.items.get(item_index).and_then(|item| item.new_id_name.as_deref())
}
pub fn bke_blendfile_link_append_context_item_newid_set(
    context: &mut BlendfileLinkAppendContext, item_index: usize, new_id_name: Option<String>,
) {
    if let Some(item) = context.items.get_mut(item_index) {
        item.new_id_name = new_id_name;
    }
}
pub fn bke_blendfile_link_append_context_item_liboverrideid_get(
    context: &BlendfileLinkAppendContext, item_index: usize,
) -> Option<&str> {
    context.items.get(item_index).and_then(|item| item.liboverride_id_name.as_deref())
}
pub fn bke_blendfile_link_append_context_item_idcode_get(
    context: &BlendfileLinkAppendContext, item_index: usize,
) -> i16 {
    context.items.get(item_index).map(|item| item.idcode).unwrap_or(0)
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LinkAppendForeachItemFlag(pub i32);
impl LinkAppendForeachItemFlag {
    pub const ONLY_DIRECT: Self = Self(1 << 0);
    pub const ONLY_INDIRECT: Self = Self(1 << 1);
    pub fn contains(self, other: Self) -> bool { self.0 & other.0 != 0 }
}
pub fn bke_blendfile_link_append_context_item_foreach(
    context: &BlendfileLinkAppendContext, flag: LinkAppendForeachItemFlag,
    mut callback: impl FnMut(usize, &BlendfileLinkAppendContextItem),
) {
    for (i, item) in context.items.iter().enumerate() {
        let indirect = item.tag.contains(LinkAppendTag::INDIRECT);
        if flag.contains(LinkAppendForeachItemFlag::ONLY_DIRECT) && indirect { continue; }
        if flag.contains(LinkAppendForeachItemFlag::ONLY_INDIRECT) && !indirect { continue; }
        callback(i, item);
    }
}
pub fn bke_blendfile_link_append_context_init_done(context: &mut BlendfileLinkAppendContext) {
    context.init_done = true;
}
fn find_in_libraries(
    context: &BlendfileLinkAppendContext, item: &BlendfileLinkAppendContextItem,
) -> Option<(usize, Id)> {
    for (library_index, library) in context.libraries.iter().enumerate() {
        if !item.libraries.is_empty() && !item.libraries.contains(&library_index) {
            continue;
        }
        if let Some(id) = library.available_ids.iter().find(|id| {
            id.id_code() == item.idcode && id.name_without_prefix() == item.name
        }) {
            return Some((library_index, id.clone()));
        }
    }
    None
}
fn do_link_append(context: &mut BlendfileLinkAppendContext, reports: &mut ReportList, append: bool) {
    for item_index in 0..context.items.len() {
        let item = context.items[item_index].clone();
        match find_in_libraries(context, &item) {
            Some((library_index, source_id)) => {
                let library_path = context.libraries[library_index].path.clone();
                let mut new_id = source_id.clone();
                if append {
                    new_id.library_path.clear();
                    // Unique local name.
                    if context.main.ids.iter().any(|id| id.name == new_id.name) {
                        for i in 1..1000 {
                            let candidate = format!("{}.{i:03}", source_id.name);
                            if !context.main.ids.iter().any(|id| id.name == candidate) {
                                new_id.name = candidate;
                                break;
                            }
                        }
                    }
                } else {
                    new_id.library_path = library_path;
                }
                if context.params.set_fake_user && new_id.users == 0 {
                    new_id.users = 1;
                }
                context.items[item_index].new_id_name = Some(new_id.name.clone());
                context.items[item_index].source_library_index = Some(library_index);
                context.main.ids.push(new_id);
            }
            None => {
                reports.messages.push(format!(
                    "ID not found in libraries: {}", item.name));
            }
        }
    }
}
/// Link items: new IDs keep their library reference.
pub fn bke_blendfile_link(context: &mut BlendfileLinkAppendContext, reports: &mut ReportList) {
    do_link_append(context, reports, false);
}
pub fn bke_blendfile_link_pack(context: &mut BlendfileLinkAppendContext, reports: &mut ReportList) {
    do_link_append(context, reports, false);
}
/// Append items: new IDs become local copies.
pub fn bke_blendfile_append(context: &mut BlendfileLinkAppendContext, reports: &mut ReportList) {
    do_link_append(context, reports, true);
}
/// Instantiate loose IDs (collections/objects) into the scene:
/// here, mark them as used.
pub fn bke_blendfile_link_append_instantiate_loose(
    context: &mut BlendfileLinkAppendContext, _reports: &mut ReportList,
) {
    for id in &mut context.main.ids {
        if id.users == 0 { id.users = 1; }
    }
}
pub fn bke_blendfile_link_append_instantiate_loose_from_bmain(
    bmain: &mut Main, _reports: &mut ReportList,
) {
    for id in &mut bmain.ids {
        if id.users == 0 { id.users = 1; }
    }
}
pub fn bke_blendfile_link_append_context_finalize(context: &mut BlendfileLinkAppendContext) {
    context.embedded_blendfile = None;
    context.init_done = false;
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum LibLinkOverride {
    None = 0,
    Create = 1,
    Reuse = 2,
}
/// Create liboverrides for linked items.
pub fn bke_blendfile_override(
    context: &mut BlendfileLinkAppendContext, reports: &mut ReportList, mode: LibLinkOverride,
) {
    if mode == LibLinkOverride::None { return; }
    for item_index in 0..context.items.len() {
        let Some(new_id_name) = context.items[item_index].new_id_name.clone() else {
            continue;
        };
        let existing = context.main.ids.iter()
            .find(|id| id.is_liboverride && id.name == new_id_name)
            .map(|id| id.name.clone());
        if mode == LibLinkOverride::Reuse {
            if let Some(existing) = existing {
                context.items[item_index].liboverride_id_name = Some(existing);
                continue;
            }
        }
        let Some(source) = context.main.ids.iter().find(|id| id.name == new_id_name).cloned()
        else { continue };
        if source.library_path.is_empty() {
            reports.messages.push(format!("Cannot override local ID: {new_id_name}"));
            continue;
        }
        let mut override_id = source.clone();
        override_id.is_liboverride = true;
        override_id.library_path.clear();
        override_id.name = format!("{}_override", source.name);
        context.items[item_index].liboverride_id_name = Some(override_id.name.clone());
        context.main.ids.push(override_id);
    }
}
/// Relocate a library to a new path, updating linked IDs.
pub fn bke_blendfile_library_relocate(
    context: &mut BlendfileLinkAppendContext, library_index: usize, new_path: &str,
    _reports: &mut ReportList,
) {
    let Some(library) = context.libraries.get_mut(library_index) else { return };
    let old_path = std::mem::replace(&mut library.path, new_path.to_owned());
    for id in &mut context.main.ids {
        if id.library_path == old_path {
            id.library_path = new_path.to_owned();
        }
    }
}
pub fn bke_blendfile_id_relocate(
    context: &mut BlendfileLinkAppendContext, item_index: usize, new_library_index: usize,
    reports: &mut ReportList,
) {
    let Some(item) = context.items.get(item_index).cloned() else { return };
    let Some(new_path) = context.libraries.get(new_library_index).map(|l| l.path.clone())
    else {
        reports.messages.push("Invalid library index for relocate".into());
        return;
    };
    if let Some(new_id_name) = &item.new_id_name {
        if let Some(id) = context.main.ids.iter_mut().find(|id| &id.name == new_id_name) {
            id.library_path = new_path;
        }
    }
    context.items[item_index].source_library_index = Some(new_library_index);
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn link_append_override() {
        let mut context = bke_blendfile_link_append_context_new(LibraryLinkParams::default());
        let ob_code = ((b'O' as i16) << 8) | b'B' as i16;
        let library = bke_blendfile_link_append_context_library_add(
            &mut context, "/lib/props.blend",
            vec![Id { name: "OBCube".into(), ..Default::default() }]);
        let item = bke_blendfile_link_append_context_item_add(&mut context, "Cube", ob_code);
        bke_blendfile_link_append_context_item_library_index_enable(&mut context, item, library);
        bke_blendfile_link_append_context_init_done(&mut context);
        let mut reports = ReportList::default();
        bke_blendfile_link(&mut context, &mut reports);
        assert_eq!(bke_blendfile_link_append_context_item_newid_get(&context, item), Some("OBCube"));
        assert_eq!(context.main.ids[0].library_path, "/lib/props.blend");
        bke_blendfile_override(&mut context, &mut reports, LibLinkOverride::Create);
        assert!(bke_blendfile_link_append_context_item_liboverrideid_get(&context, item).is_some());
        // Append makes a local copy with a unique name.
        let item2 = bke_blendfile_link_append_context_item_add(&mut context, "Cube", ob_code);
        bke_blendfile_append(&mut context, &mut reports);
        let appended = bke_blendfile_link_append_context_item_newid_get(&context, item2).unwrap();
        assert_ne!(appended, "OBCube");
        assert!(context.main.ids.iter().find(|id| id.name == appended).unwrap()
            .library_path.is_empty());
    }
}

//! Rust equivalent of upstream `wm_files_link.cc`: link/append,
//! linked-ID relocate and library relocate/reload operators over
//! stand-in context/operator/library records. Blendfile link/append
//! context execution, ID remapping and file-select are recorded
//! actions; poll/flag composition, path validation, item filtering and
//! operator tables are real logic.

pub const ORIGINAL_PATH: &str = "source/blender/windowmanager/intern/wm_files_link.cc";
pub const ORIGINAL_LINES: u32 = 1102;
pub const STATUS: &str =
    "written-partial: BLO link/append/relocate context execution, ID remap and file-select recorded, not executed; validation/flag/operator logic implemented";

pub const OPERATOR_RUNNING_MODAL: u32 = 1 << 0;
pub const OPERATOR_CANCELLED: u32 = 1 << 1;
pub const OPERATOR_FINISHED: u32 = 1 << 2;
pub const OPTYPE_REGISTER: u32 = 1 << 0;
pub const OPTYPE_UNDO: u32 = 1 << 1;
pub const OPTYPE_INTERNAL: u32 = 1 << 8;

/// File-select flags (DNA_space_enums.h).
pub const FILE_RELPATH: i32 = 1 << 1;
pub const FILE_LINK: i32 = 1 << 2;
pub const FILE_AUTOSELECT: i32 = 1 << 4;
pub const FILE_ACTIVE_COLLECTION: i32 = 1 << 5;
/// Library link/append flags (BLO_readfile.hh).
pub const BLO_LIBLINK_APPEND_SET_FAKEUSER: i32 = 1 << 19;
pub const BLO_LIBLINK_APPEND_RECURSIVE: i32 = 1 << 20;
pub const BLO_LIBLINK_APPEND_LOCAL_ID_REUSE: i32 = 1 << 21;
pub const BLO_LIBLINK_APPEND_ASSET_DATA_CLEAR: i32 = 1 << 22;
pub const BLO_LIBLINK_OBDATA_INSTANCE: i32 = 1 << 24;
pub const BLO_LIBLINK_COLLECTION_INSTANCE: i32 = 1 << 25;
/// `MAIN_ID_SESSION_UID_UNSET`.
pub const MAIN_ID_SESSION_UID_UNSET: u32 = 0;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct LinkContext {
    pub window_active: bool,
    pub edit_object: bool,
    pub blendfile_path: String,
    pub filepath_last_library: String,
    pub has_scene: bool,
    pub scene_is_linked: bool,
    pub scene_name: String,
    pub has_view_layer: bool,
}

/// Operator properties shared by link/append/relocate.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LinkAppendProps {
    pub filepath: String,
    pub filepath_is_set: bool,
    pub directory: String,
    pub filename: String,
    /// Selected files collection (`files`); empty = single item mode.
    pub files: Vec<String>,
    pub link: bool,
    pub autoselect: bool,
    pub active_collection: bool,
    pub relative_path: Option<bool>,
    pub use_recursive: bool,
    pub set_fake: bool,
    pub do_reuse_local_id: bool,
    pub clear_asset_data: bool,
    pub instance_collections: bool,
    pub instance_object_data: bool,
    pub id_session_uid: u32,
    pub library: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LinkAction {
    AddFileSelect,
    SetFilepath(String),
    DeselectAll,
    TagPreExisting(bool),
    LinkItems { libraries: Vec<String>, items: Vec<(String, String)> },
    AppendItems,
    CallPack,
    InstantiateLoose,
    RecalcLibObjects,
    TagSceneForDepsgraph,
    RememberLastLibrary(String),
    RelocateId { group: String, name: String },
    RelocateLibrary { library: String, to: String, reload: bool },
    ReportError(String),
    ReportWarning(String),
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct LinkOutcome {
    pub status: u32,
    pub actions: Vec<LinkAction>,
    pub flag: i32,
}

/// `wm_link_append_poll`: window must be active and not in edit mode
/// (linking changes the active object).
pub fn link_append_poll(ctx: &LinkContext) -> bool {
    if ctx.window_active {
        if ctx.edit_object {
            return false;
        }
        return true;
    }
    false
}

/// `wm_link_append_invoke`: seed filepath from the last library or the
/// current file's directory, then open file-select.
pub fn link_append_invoke(ctx: &LinkContext, props: &mut LinkAppendProps) -> LinkOutcome {
    let mut out = LinkOutcome { status: OPERATOR_RUNNING_MODAL, ..Default::default() };
    if !props.filepath_is_set {
        if !ctx.filepath_last_library.is_empty() {
            props.filepath = ctx.filepath_last_library.clone();
            out.actions.push(LinkAction::SetFilepath(props.filepath.clone()));
        } else if !ctx.blendfile_path.is_empty() {
            let dir = parent_dir(&ctx.blendfile_path);
            props.filepath = dir.clone();
            out.actions.push(LinkAction::SetFilepath(dir));
        }
    }
    out.actions.push(LinkAction::AddFileSelect);
    out
}

pub fn parent_dir(path: &str) -> String {
    match path.rfind('/') {
        Some(idx) => path[..=idx].to_string(),
        None => String::new(),
    }
}

pub fn join_path(dir: &str, name: &str) -> String {
    if dir.is_empty() || dir.ends_with('/') {
        format!("{dir}{name}")
    } else {
        format!("{dir}/{name}")
    }
}

pub fn is_relative_path(path: &str) -> bool {
    path.starts_with("//")
}

/// `wm_link_append_flag`: append-only flags are skipped when linking.
pub fn link_append_flag(props: &LinkAppendProps) -> i32 {
    let mut flag = 0;
    if props.autoselect {
        flag |= FILE_AUTOSELECT;
    }
    if props.active_collection {
        flag |= FILE_ACTIVE_COLLECTION;
    }
    if props.relative_path == Some(true) {
        flag |= FILE_RELPATH;
    }
    if props.link {
        flag |= FILE_LINK;
    } else {
        if props.use_recursive {
            flag |= BLO_LIBLINK_APPEND_RECURSIVE;
        }
        if props.set_fake {
            flag |= BLO_LIBLINK_APPEND_SET_FAKEUSER;
        }
        if props.do_reuse_local_id {
            flag |= BLO_LIBLINK_APPEND_LOCAL_ID_REUSE;
        }
        if props.clear_asset_data {
            flag |= BLO_LIBLINK_APPEND_ASSET_DATA_CLEAR;
        }
    }
    if props.instance_collections {
        flag |= BLO_LIBLINK_COLLECTION_INSTANCE;
    }
    if props.instance_object_data {
        flag |= BLO_LIBLINK_OBDATA_INSTANCE;
    }
    flag
}

/// Exploded library path (`BKE_blendfile_library_path_explode`):
/// `<lib>.blend/<Group>/<Name>`; group/name may be absent.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LibraryPath {
    pub libname: String,
    pub group: Option<String>,
    pub name: Option<String>,
    pub valid: bool,
}

pub fn explode_library_path(filepath: &str) -> LibraryPath {
    let marker = ".blend/";
    if let Some(idx) = filepath.find(marker) {
        let lib_end = idx + ".blend".len();
        let rest = &filepath[lib_end + 1..];
        let mut parts = rest.splitn(2, '/');
        let group = parts.next().filter(|s| !s.is_empty()).map(|s| s.to_string());
        let name = parts.next().filter(|s| !s.is_empty()).map(|s| s.to_string());
        LibraryPath { libname: filepath[..lib_end].to_string(), group, name, valid: true }
    } else if filepath.ends_with(".blend") {
        LibraryPath { libname: filepath.to_string(), group: None, name: None, valid: true }
    } else {
        LibraryPath { libname: String::new(), group: None, name: None, valid: false }
    }
}

pub fn has_blend_extension(path: &str) -> bool {
    path.ends_with(".blend")
}

/// ID type info the item poll needs: linkable and appendable are
/// separate properties of the ID type.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct IdTypeInfo {
    pub linkable: bool,
    pub appendable: bool,
}

/// `wm_link_append_item_poll`.
pub fn link_append_item_poll(
    filepath: &str,
    group: Option<&str>,
    name: Option<&str>,
    do_append: bool,
    id_type: IdTypeInfo,
    actions: &mut Vec<LinkAction>,
) -> bool {
    if group.is_none() || name.is_none() {
        return false;
    }
    let allowed = if do_append { id_type.appendable } else { id_type.linkable };
    if !allowed {
        let verb = if do_append { "append" } else { "link" };
        actions.push(LinkAction::ReportError(format!(
            "'{filepath}': cannot {verb} data-block of type '{}'",
            group.unwrap_or("")
        )));
        return false;
    }
    true
}

fn resolve_filepath(ctx: &LinkContext, props: &LinkAppendProps) -> String {
    let root = if is_relative_path(&props.directory) {
        // Relative to the current blend file directory.
        let base = parent_dir(&ctx.blendfile_path);
        join_path(&base, props.directory.trim_start_matches("//"))
    } else {
        props.directory.clone()
    };
    join_path(&root, &props.filename)
}

fn cancelled(actions: Vec<LinkAction>, flag: i32) -> LinkOutcome {
    LinkOutcome { status: OPERATOR_CANCELLED, actions, flag }
}

/// `wm_link_append_exec`. `id_type_for_group` resolves ID type info;
/// `context_empty` models an empty link/append context after filtering.
pub fn link_append_exec(
    ctx: &LinkContext,
    props: &LinkAppendProps,
    id_type_for_group: impl Fn(&str) -> IdTypeInfo,
    context_empty: bool,
) -> LinkOutcome {
    let mut actions = Vec::new();
    let filepath = resolve_filepath(ctx, props);
    let exploded = explode_library_path(&filepath);
    if !ctx.blendfile_path.is_empty()
        && (ctx.blendfile_path == filepath || ctx.blendfile_path == exploded.libname)
    {
        actions.push(LinkAction::ReportError(format!(
            "'{filepath}': cannot use current file as library"
        )));
        return cancelled(actions, 0);
    }
    if exploded.group.is_none() {
        actions.push(LinkAction::ReportError(format!("'{filepath}': nothing indicated")));
        return cancelled(actions, 0);
    }
    if !exploded.valid {
        actions.push(LinkAction::ReportError(format!("'{filepath}': not a library")));
        return cancelled(actions, 0);
    }
    if props.files.is_empty() && exploded.name.is_none() {
        actions.push(LinkAction::ReportError(format!("'{filepath}': nothing indicated")));
        return cancelled(actions, 0);
    }
    let mut flag = link_append_flag(props);
    let do_append = flag & FILE_LINK == 0;
    if ctx.has_view_layer && props.autoselect {
        actions.push(LinkAction::DeselectAll);
    }
    if ctx.has_scene && ctx.scene_is_linked {
        actions.push(LinkAction::ReportWarning(format!(
            "Scene '{}' is linked, instantiation of objects is disabled",
            ctx.scene_name
        )));
        flag &= !(BLO_LIBLINK_COLLECTION_INSTANCE | BLO_LIBLINK_OBDATA_INSTANCE);
    }
    actions.push(LinkAction::TagPreExisting(true));
    // Collect items: multi-file selection or the single indicated item.
    let mut libraries: Vec<String> = Vec::new();
    let mut items: Vec<(String, String)> = Vec::new();
    if !props.files.is_empty() {
        for file in &props.files {
            let item_path = join_path(&props.directory, file);
            let ex = explode_library_path(&item_path);
            if ex.valid {
                let mut sink = Vec::new();
                let info = ex.group.as_deref().map(&id_type_for_group).unwrap_or_default();
                if link_append_item_poll(
                    &item_path,
                    ex.group.as_deref(),
                    ex.name.as_deref(),
                    do_append,
                    info,
                    &mut sink,
                ) {
                    if !libraries.contains(&ex.libname) {
                        libraries.push(ex.libname.clone());
                    }
                    items.push((ex.group.unwrap_or_default(), ex.name.unwrap_or_default()));
                }
            }
        }
    } else {
        let info = exploded.group.as_deref().map(&id_type_for_group).unwrap_or_default();
        if link_append_item_poll(
            &filepath,
            exploded.group.as_deref(),
            exploded.name.as_deref(),
            do_append,
            info,
            &mut actions,
        ) {
            libraries.push(exploded.libname.clone());
            items.push((
                exploded.group.clone().unwrap_or_default(),
                exploded.name.clone().unwrap_or_default(),
            ));
        }
    }
    if context_empty || items.is_empty() {
        actions.push(LinkAction::TagPreExisting(false));
        return cancelled(actions, flag);
    }
    actions.push(LinkAction::LinkItems { libraries, items });
    actions.push(LinkAction::RecalcLibObjects);
    if do_append {
        actions.push(LinkAction::AppendItems);
    }
    actions.push(LinkAction::InstantiateLoose);
    actions.push(LinkAction::TagPreExisting(false));
    if ctx.has_scene {
        actions.push(LinkAction::TagSceneForDepsgraph);
    }
    actions.push(LinkAction::RememberLastLibrary(props.directory.clone()));
    LinkOutcome { status: OPERATOR_FINISHED, actions, flag }
}

/// Existing linked ID being relocated.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LinkedId {
    pub name: String,
    pub type_name: String,
    pub is_linked: bool,
    pub library_filepath_abs: String,
}

/// `wm_id_linked_relocate_exec`.
pub fn id_linked_relocate_exec(
    ctx: &LinkContext,
    props: &LinkAppendProps,
    existing: Option<&LinkedId>,
) -> LinkOutcome {
    let mut actions = Vec::new();
    let filepath = resolve_filepath(ctx, props);
    let exploded = explode_library_path(&filepath);
    if !ctx.blendfile_path.is_empty()
        && (ctx.blendfile_path == filepath || ctx.blendfile_path == exploded.libname)
    {
        actions.push(LinkAction::ReportError(format!(
            "'{filepath}': cannot use current file as library"
        )));
        return cancelled(actions, 0);
    }
    if !exploded.valid {
        actions.push(LinkAction::ReportError(format!("'{filepath}': not a library")));
        return cancelled(actions, 0);
    }
    let (group, name) = match (&exploded.group, &exploded.name) {
        (Some(g), Some(n)) => (g.clone(), n.clone()),
        _ => {
            actions.push(LinkAction::ReportError(format!("'{filepath}': nothing indicated")));
            return cancelled(actions, 0);
        }
    };
    let existing = match existing {
        Some(id) if id.is_linked => id,
        _ => {
            actions.push(LinkAction::ReportError(
                "No valid existing linked ID given to relocate".to_string(),
            ));
            return cancelled(actions, 0);
        }
    };
    if existing.type_name != group {
        actions.push(LinkAction::ReportError(format!(
            "Selected ID '{name}' is a {group}, cannot be used to relocate existing linked ID '{}' which is a {}",
            existing.name, existing.type_name
        )));
        return cancelled(actions, 0);
    }
    if existing.name == name && existing.library_filepath_abs == exploded.libname {
        actions.push(LinkAction::ReportError(format!(
            "Selected ID '{name}' seems to be the same as the relocated ID '{}', use 'Reload' instead",
            existing.name
        )));
        return cancelled(actions, 0);
    }
    let flag = link_append_flag(props);
    if ctx.has_view_layer && props.autoselect {
        actions.push(LinkAction::DeselectAll);
    }
    actions.push(LinkAction::TagPreExisting(true));
    actions.push(LinkAction::RelocateId { group, name });
    actions.push(LinkAction::TagPreExisting(false));
    if ctx.has_scene {
        actions.push(LinkAction::TagSceneForDepsgraph);
    }
    actions.push(LinkAction::RememberLastLibrary(props.directory.clone()));
    LinkOutcome { status: OPERATOR_FINISHED, actions, flag }
}

/// `wm_file_link_append_datablock_ex` + `WM_file_link_datablock` /
/// `WM_file_append_datablock`: single data-block by type code and name;
/// pack implies link-then-pack instead of append.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DatablockMode {
    Link,
    Append,
    Pack,
}
pub fn file_link_append_datablock(
    ctx: &LinkContext,
    filepath: &str,
    id_name: &str,
    flag: i32,
    mode: DatablockMode,
) -> (bool, Vec<LinkAction>) {
    let mut actions = Vec::new();
    if !ctx.blendfile_path.is_empty() && ctx.blendfile_path == filepath {
        return (false, actions);
    }
    let _ = flag;
    actions.push(LinkAction::TagPreExisting(true));
    actions.push(LinkAction::LinkItems {
        libraries: vec![filepath.to_string()],
        items: vec![(String::new(), id_name.to_string())],
    });
    match mode {
        DatablockMode::Link => {}
        DatablockMode::Append => actions.push(LinkAction::AppendItems),
        DatablockMode::Pack => actions.push(LinkAction::CallPack),
    }
    actions.push(LinkAction::InstantiateLoose);
    actions.push(LinkAction::TagPreExisting(false));
    (true, actions)
}

/// Library record for relocate/reload.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LibraryRecord {
    pub name: String,
    pub filepath_abs: String,
    pub has_parent: bool,
    pub exists: bool,
}

/// `wm_lib_relocate_invoke`: indirectly linked libraries cannot move.
pub fn lib_relocate_invoke(
    library: Option<&LibraryRecord>,
    props: &mut LinkAppendProps,
) -> LinkOutcome {
    let mut out = LinkOutcome::default();
    match library {
        Some(lib) => {
            if lib.has_parent {
                out.actions.push(LinkAction::ReportError(format!(
                    "Cannot relocate indirectly linked library '{}'",
                    lib.filepath_abs
                )));
                out.status = OPERATOR_CANCELLED;
                return out;
            }
            props.filepath = lib.filepath_abs.clone();
            out.actions.push(LinkAction::SetFilepath(lib.filepath_abs.clone()));
            out.actions.push(LinkAction::AddFileSelect);
            out.status = OPERATOR_RUNNING_MODAL;
            out
        }
        None => {
            out.status = OPERATOR_CANCELLED;
            out
        }
    }
}

/// `WM_lib_reload`: validates extension and existence, then relocates
/// the library onto itself with reload semantics.
pub fn lib_reload(lib: &LibraryRecord) -> Vec<LinkAction> {
    let mut actions = Vec::new();
    if !has_blend_extension(&lib.filepath_abs) {
        actions.push(LinkAction::ReportError(format!(
            "'{}' is not a valid library filepath",
            lib.filepath_abs
        )));
        return actions;
    }
    if !lib.exists {
        actions.push(LinkAction::ReportError(format!(
            "Trying to reload library '{}' from invalid path '{}'",
            lib.name, lib.filepath_abs
        )));
        return actions;
    }
    actions.push(LinkAction::TagPreExisting(true));
    actions.push(LinkAction::RelocateLibrary {
        library: lib.name.clone(),
        to: lib.filepath_abs.clone(),
        reload: true,
    });
    actions.push(LinkAction::RecalcLibObjects);
    actions.push(LinkAction::TagPreExisting(false));
    actions
}

/// `wm_lib_relocate_exec_do` (`do_reload` distinguishes reload exec).
pub fn lib_relocate_exec_do(
    ctx: &LinkContext,
    props: &LinkAppendProps,
    library: Option<&LibraryRecord>,
    do_reload: bool,
    target_exists: bool,
) -> LinkOutcome {
    let mut actions = Vec::new();
    let lib = match library {
        Some(lib) => lib,
        None => return cancelled(actions, 0),
    };
    if lib.has_parent && !do_reload {
        actions.push(LinkAction::ReportError(format!(
            "Cannot relocate indirectly linked library '{}'",
            lib.filepath_abs
        )));
        return cancelled(actions, 0);
    }
    let filepath = resolve_filepath(ctx, props);
    let exploded = explode_library_path(&filepath);
    let libname = if exploded.libname.is_empty() { filepath.clone() } else { exploded.libname };
    if !has_blend_extension(&libname) {
        actions.push(LinkAction::ReportError("Not a library".to_string()));
        return cancelled(actions, 0);
    }
    if !target_exists {
        actions.push(LinkAction::ReportError(format!(
            "Trying to relocate library '{}' to invalid path '{}'",
            lib.name, filepath
        )));
        return cancelled(actions, 0);
    }
    actions.push(LinkAction::TagPreExisting(true));
    actions.push(LinkAction::RelocateLibrary {
        library: lib.name.clone(),
        to: libname,
        reload: do_reload,
    });
    actions.push(LinkAction::RecalcLibObjects);
    actions.push(LinkAction::TagPreExisting(false));
    LinkOutcome { status: OPERATOR_FINISHED, actions, flag: 0 }
}

/// Operator type table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperatorType {
    pub name: &'static str,
    pub idname: &'static str,
    pub description: &'static str,
    pub flag: u32,
    pub has_invoke: bool,
    pub has_exec: bool,
    pub has_poll: bool,
}
pub const OPERATOR_TYPES: [OperatorType; 5] = [
    OperatorType {
        name: "Link",
        idname: "WM_OT_link",
        description: "Link from a Library .blend file",
        flag: OPTYPE_UNDO,
        has_invoke: true,
        has_exec: true,
        has_poll: true,
    },
    OperatorType {
        name: "Append",
        idname: "WM_OT_append",
        description: "Append from a Library .blend file",
        flag: OPTYPE_UNDO,
        has_invoke: true,
        has_exec: true,
        has_poll: true,
    },
    OperatorType {
        name: "Relocate Linked ID",
        idname: "WM_OT_id_linked_relocate",
        description: "Relocate the given linked ID to another library file",
        flag: OPTYPE_INTERNAL | OPTYPE_REGISTER | OPTYPE_UNDO,
        has_invoke: true,
        has_exec: true,
        has_poll: true,
    },
    OperatorType {
        name: "Relocate Library",
        idname: "WM_OT_lib_relocate",
        description: "Relocate the given library to one or several others",
        flag: OPTYPE_UNDO,
        has_invoke: true,
        has_exec: true,
        has_poll: false,
    },
    OperatorType {
        name: "Reload Library",
        idname: "WM_OT_lib_reload",
        description: "Reload the given library",
        flag: OPTYPE_UNDO,
        has_invoke: false,
        has_exec: true,
        has_poll: false,
    },
];

/// Common property defaults (`wm_link_append_properties_common`):
/// `is_link`/`is_relocate` drive the boolean defaults.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CommonPropertyDefaults {
    pub link: bool,
    pub autoselect: bool,
    pub active_collection: bool,
    pub instance_collections: bool,
    pub instance_object_data: bool,
    pub set_fake: bool,
    pub use_recursive: bool,
}
pub fn common_property_defaults(is_link: bool, is_relocate: bool) -> CommonPropertyDefaults {
    CommonPropertyDefaults {
        link: is_link || is_relocate,
        autoselect: true,
        active_collection: !is_relocate,
        instance_collections: is_link && !is_relocate,
        instance_object_data: !is_relocate,
        set_fake: false,
        use_recursive: true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn ctx() -> LinkContext {
        LinkContext {
            window_active: true,
            blendfile_path: "/work/current.blend".into(),
            has_scene: true,
            has_view_layer: true,
            ..Default::default()
        }
    }
    fn props() -> LinkAppendProps {
        LinkAppendProps {
            directory: "/lib/assets.blend/Object/".into(),
            filename: "Cube".into(),
            autoselect: true,
            active_collection: true,
            instance_collections: true,
            instance_object_data: true,
            ..Default::default()
        }
    }
    #[test]
    fn poll_and_flag_composition() {
        assert!(link_append_poll(&ctx()));
        let mut edit = ctx();
        edit.edit_object = true;
        assert!(!link_append_poll(&edit));
        let mut p = props();
        p.link = true;
        p.use_recursive = true;
        let flag = link_append_flag(&p);
        assert!(flag & FILE_LINK != 0);
        assert_eq!(flag & BLO_LIBLINK_APPEND_RECURSIVE, 0);
        p.link = false;
        assert!(link_append_flag(&p) & BLO_LIBLINK_APPEND_RECURSIVE != 0);
    }
    #[test]
    fn append_exec_happy_and_current_file_rejected() {
        let out = link_append_exec(&ctx(), &props(), |_| IdTypeInfo { linkable: true, appendable: true }, false);
        assert_eq!(out.status, OPERATOR_FINISHED);
        assert!(out.actions.iter().any(|a| matches!(a, LinkAction::AppendItems)));
        let mut p = props();
        p.directory = "/work/".into();
        p.filename = "current.blend".into();
        let out = link_append_exec(&ctx(), &p, |_| IdTypeInfo::default(), false);
        assert_eq!(out.status, OPERATOR_CANCELLED);
    }
    #[test]
    fn explode_and_relocate_checks() {
        let ex = explode_library_path("/lib/a.blend/Material/Red");
        assert_eq!(ex.libname, "/lib/a.blend");
        assert_eq!(ex.group.as_deref(), Some("Material"));
        assert_eq!(ex.name.as_deref(), Some("Red"));
        let existing = LinkedId {
            name: "Red".into(),
            type_name: "Material".into(),
            is_linked: true,
            library_filepath_abs: "/lib/a.blend".into(),
        };
        let mut p = props();
        p.directory = "/lib/a.blend/Material/".into();
        p.filename = "Red".into();
        let out = id_linked_relocate_exec(&ctx(), &p, Some(&existing));
        assert_eq!(out.status, OPERATOR_CANCELLED);
    }
    #[test]
    fn library_reload_validation() {
        let bad = LibraryRecord { name: "x".into(), filepath_abs: "/x.txt".into(), exists: true, ..Default::default() };
        assert!(matches!(lib_reload(&bad)[0], LinkAction::ReportError(_)));
        let good = LibraryRecord { name: "x".into(), filepath_abs: "/x.blend".into(), exists: true, ..Default::default() };
        assert!(lib_reload(&good).iter().any(|a| matches!(a, LinkAction::RelocateLibrary { reload: true, .. })));
    }
}

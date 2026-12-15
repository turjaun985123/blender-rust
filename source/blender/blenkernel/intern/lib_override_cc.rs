//! Library overrides: local editable copies of linked data-blocks, their
//! property operations, hierarchy creation, resync after the linked
//! library changes, validation, update (apply) and deletion.
//!
//! Self-contained graph model: IDs are indices; an ID's overridable
//! property values live in a value map keyed by RNA path, so diffing
//! (operations create), restoring and applying overrides are real
//! computations over that map. RNA reflection, depsgraph, blend IO and
//! the full group-tagging machinery are represented by link flags and
//! report events.

use std::collections::{HashMap, HashSet};

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/lib_override.cc";
pub const ORIGINAL_LINES: usize = 5729;
pub const STATUS: &str = "written-partial: RNA struct override diff/apply/restore over real DNA, depsgraph tagging, blend-file resync I/O, collection/view-layer resync, shape-key and pose internals, and threaded main operations-create are modelled over an explicit ID graph with RNA-path value maps; group-tagging hierarchy rules are simplified to link-flag traversal";

// Constants verified against DNA_ID.h / BKE_lib_override.hh / BKE_lib_query.hh.
pub mod op {
    pub const NOOP: i16 = 0;
    pub const REPLACE: i16 = 1;
    pub const ADD: i16 = 101;
    pub const SUBTRACT: i16 = 102;
    pub const MULTIPLY: i16 = 103;
    pub const INSERT_AFTER: i16 = 201;
    pub const INSERT_BEFORE: i16 = 202;
    pub const CUSTOM: i16 = 255;
}
pub mod op_flag {
    pub const MANDATORY: i16 = 1 << 0;
    pub const LOCKED: i16 = 1 << 1;
    pub const IDPOINTER_MATCH_REFERENCE: i16 = 1 << 8;
    pub const IDPOINTER_ITEM_USE_ID: i16 = 1 << 9;
}
pub mod prop_tag {
    pub const UNUSED: i16 = 1 << 0;
    pub const NEEDS_RESTORE: i16 = 1 << 1;
}
pub const LIBOVERRIDE_FLAG_NO_HIERARCHY: u32 = 1 << 0;
pub const LIBOVERRIDE_FLAG_SYSTEM_DEFINED: u32 = 1 << 1;

pub mod runtime_tag {
    pub const NEEDS_RELOAD: u32 = 1 << 0;
    pub const NEEDS_RESTORE: u32 = 1 << 1;
    pub const RESYNC_ISOLATED_FROM_ROOT: u32 = 1 << 2;
    pub const NEED_RESYNC_ORIGINAL: u32 = 1 << 3;
}

pub const ID_TAG_EXTERN: i32 = 1 << 0;
pub const ID_TAG_INDIRECT: i32 = 1 << 1;
pub const ID_TAG_MISSING: i32 = 1 << 3;
pub const ID_TAG_LIBOVERRIDE_REFOK: i32 = 1 << 6;
pub const ID_TAG_LIBOVERRIDE_AUTOREFRESH: i32 = 1 << 7;
pub const ID_TAG_LIBOVERRIDE_NEED_RESYNC: i32 = 1 << 8;
pub const ID_TAG_DOIT: i32 = 1 << 31;
pub const ID_FLAG_LIB_OVERRIDE_REAL: i32 = 1 << 8;
pub const ID_FLAG_FAKEUSER: i32 = 1 << 9;
pub const ID_FLAG_EMBEDDED_DATA: i32 = 1 << 10;
pub const ID_FLAG_EMBEDDED_DATA_LIB_OVERRIDE: i32 = 1 << 12;
pub const ID_FLAG_LIB_OVERRIDE_RESYNC_LEFTOVER: i32 = 1 << 13;
pub const IDTYPE_FLAGS_NO_LIBLINKING: u32 = 1 << 1;
pub const G_LIBOVERRIDE_NO_AUTO_RESYNC: u32 = 1 << 0;

pub mod cb {
    pub const NEVER_NULL: u32 = 1 << 0;
    pub const INDIRECT_USAGE: u32 = 1 << 2;
    pub const EMBEDDED: u32 = 1 << 4;
    pub const LOOPBACK: u32 = 1 << 6;
    pub const USER: u32 = 1 << 12;
    pub const OVERRIDE_LIBRARY_REFERENCE: u32 = 1 << 16;
    pub const OVERRIDE_LIBRARY_HIERARCHY_ROOT: u32 = 1 << 17;
    pub const OVERRIDE_LIBRARY_NOT_OVERRIDABLE: u32 = 1 << 18;
    pub const OVERRIDE_LIBRARY_HIERARCHY_DEFAULT: u32 = 1 << 19;
}

pub const fn id_code(a: u8, b: u8) -> i16 {
    (a as i16) | ((b as i16) << 8)
}
pub const ID_OB: i16 = id_code(b'O', b'B');
pub const ID_GR: i16 = id_code(b'G', b'R');
pub const ID_SCE: i16 = id_code(b'S', b'C');
pub const ID_AR: i16 = id_code(b'A', b'R');
pub const ID_LI: i16 = id_code(b'L', b'I');

pub type IdIndex = usize;

/// A property value at an RNA path (the diff/apply currency here).
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Bool(bool),
    Int(i64),
    Float(f64),
    Text(String),
    IdPtr(Option<IdIndex>),
    /// Collection item names, for insert operations.
    Items(Vec<String>),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Operation {
    pub operation: i16,
    pub flag: i16,
    pub tag: i16,
    pub subitem_reference_name: Option<String>,
    pub subitem_local_name: Option<String>,
    pub subitem_reference_index: i32,
    pub subitem_local_index: i32,
    pub subitem_reference_id: Option<IdIndex>,
    pub subitem_local_id: Option<IdIndex>,
    pub label: Option<String>,
    pub tooltip: Option<String>,
    /// Local value captured by diffing (RNA stores it in the ID itself).
    pub local_value: Option<Value>,
}

impl Default for Operation {
    fn default() -> Self {
        Self {
            operation: op::NOOP,
            flag: 0,
            tag: 0,
            subitem_reference_name: None,
            subitem_local_name: None,
            subitem_reference_index: -1,
            subitem_local_index: -1,
            subitem_reference_id: None,
            subitem_local_id: None,
            label: None,
            tooltip: None,
            local_value: None,
        }
    }
}

impl Operation {
    pub fn replace(local_value: Value) -> Self {
        Self { operation: op::REPLACE, local_value: Some(local_value), ..Default::default() }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Property {
    pub rna_path: String,
    pub operations: Vec<Operation>,
    pub tag: i16,
    pub rna_prop_type: u32,
}

#[derive(Clone, Debug, Default)]
pub struct OverrideLibrary {
    pub reference: Option<IdIndex>,
    pub hierarchy_root: Option<IdIndex>,
    pub properties: Vec<Property>,
    pub flag: u32,
    pub runtime_tag: u32,
    /// Lazily built RNA-path -> property index cache.
    pub rna_path_map: Option<HashMap<String, usize>>,
}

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
    pub values: HashMap<String, Value>,
    pub override_library: Option<OverrideLibrary>,
    pub newid: Option<IdIndex>,
    pub embedded_owner: Option<IdIndex>,
    pub shape_key: Option<IdIndex>,
    /// (rna_path, array_index) of animation curves on this ID.
    pub fcurves: Vec<(String, i32)>,
    pub is_armature_object: bool,
    pub in_pose_mode: bool,
    pub restore_pose_mode: bool,
    pub has_pose: bool,
    pub pose_recalc: bool,
    pub collection_objects: Vec<IdIndex>,
    /// Sub-data items flagged local by make-local (modifiers, constraints,
    /// NLA tracks, bone collections, camera background images, ...).
    pub subdata_items: usize,
    pub subdata_local_items: usize,
    pub deleted: bool,
    /// Library filepath (library IDs only), for resync matching.
    pub filepath: String,
    /// Runtime parent library (library IDs only).
    pub parent_library: Option<IdIndex>,
    pub temp_index: i32,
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
            type_flags: 0,
            links: Vec::new(),
            values: HashMap::new(),
            override_library: None,
            newid: None,
            embedded_owner: None,
            shape_key: None,
            fcurves: Vec::new(),
            is_armature_object: false,
            in_pose_mode: false,
            restore_pose_mode: false,
            has_pose: false,
            pose_recalc: false,
            collection_objects: Vec::new(),
            subdata_items: 0,
            subdata_local_items: 0,
            deleted: false,
            filepath: String::new(),
            parent_library: None,
            temp_index: 0,
        }
    }
    pub fn is_linked(&self) -> bool {
        self.lib.is_some()
    }
    pub fn is_missing(&self) -> bool {
        self.tag & ID_TAG_MISSING != 0
    }
    pub fn is_override_real(&self) -> bool {
        self.flag & ID_FLAG_LIB_OVERRIDE_REAL != 0
            && self.override_library.as_ref().is_some_and(|o| o.reference.is_some())
    }
    pub fn is_override_virtual(&self) -> bool {
        self.flag & ID_FLAG_EMBEDDED_DATA_LIB_OVERRIDE != 0 && self.override_library.is_none()
    }
    pub fn is_override(&self) -> bool {
        self.is_override_real() || self.is_override_virtual()
    }
    pub fn is_hierarchy_root(&self) -> bool {
        !self.is_override_real()
            || self.override_library.as_ref().and_then(|o| o.hierarchy_root).is_none()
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
    pub fn find_override_of(&self, reference: IdIndex) -> Option<IdIndex> {
        self.ids.iter().position(|id| {
            !id.deleted
                && id.override_library.as_ref().and_then(|o| o.reference) == Some(reference)
        })
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct OverrideReport {
    pub deg_tagged: Vec<IdIndex>,
    pub deg_relations_tagged: bool,
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
}

pub fn is_auto_resync_enabled(user_no_auto_resync: bool, fileflags: u32) -> bool {
    !user_no_auto_resync && fileflags & G_LIBOVERRIDE_NO_AUTO_RESYNC == 0
}

fn object_posemode_transfer(main: &mut Main, dst: IdIndex, src: IdIndex) {
    if main.ids[src].code == ID_OB
        && main.ids[dst].code == ID_OB
        && main.ids[src].is_armature_object
        && main.ids[src].in_pose_mode
    {
        main.ids[dst].restore_pose_mode = main.ids[dst].in_pose_mode;
        main.ids[dst].in_pose_mode = true;
    }
}

/// Override data for an ID, resolving virtual (embedded) overrides to
/// their owner. Returns `(owner, has_override)`.
pub fn lib_override_library_get(main: &Main, id: IdIndex) -> (IdIndex, bool) {
    if main.ids[id].flag & ID_FLAG_EMBEDDED_DATA_LIB_OVERRIDE != 0 {
        let owner = main.ids[id].embedded_owner.unwrap_or(id);
        return (owner, main.ids[owner].override_library.is_some());
    }
    (id, main.ids[id].override_library.is_some())
}

/// Initialise empty override data; new overrides are system-defined
/// until higher-level code clears the flag.
pub fn lib_override_library_init(main: &mut Main, local: IdIndex, reference: Option<IdIndex>) {
    debug_assert!(reference.is_none_or(|r| main.ids[r].is_linked()));
    debug_assert!(main.ids[local].override_library.is_none());
    if let Some(r) = reference {
        main.ids[r].users += 1;
    }
    main.ids[local].override_library = Some(OverrideLibrary {
        reference,
        flag: LIBOVERRIDE_FLAG_SYSTEM_DEFINED,
        ..Default::default()
    });
    main.ids[local].flag |= ID_FLAG_LIB_OVERRIDE_REAL;
    main.ids[local].tag &= !ID_TAG_LIBOVERRIDE_REFOK;
}

pub fn lib_override_library_clear(main: &mut Main, local: IdIndex, do_id_user: bool) {
    if let Some(ov) = &mut main.ids[local].override_library {
        ov.properties.clear();
        ov.rna_path_map = None;
        if do_id_user {
            if let Some(r) = ov.reference {
                main.ids[r].users -= 1;
            }
        }
    }
}

pub fn lib_override_library_free(main: &mut Main, local: IdIndex, do_id_user: bool) {
    lib_override_library_clear(main, local, do_id_user);
    main.ids[local].override_library = None;
}

pub fn lib_override_library_tag_set(main: &mut Main, local: IdIndex, tag: u32, value: bool) {
    if let Some(ov) = &mut main.ids[local].override_library {
        if value {
            ov.runtime_tag |= tag;
        } else {
            ov.runtime_tag &= !tag;
        }
    }
}

/// Copy override data from `src` to `dst` (properties only on full copy).
pub fn lib_override_library_copy(main: &mut Main, dst: IdIndex, src: IdIndex, full: bool) {
    debug_assert!(main.ids[src].is_override());
    for flag in [ID_FLAG_LIB_OVERRIDE_REAL, ID_FLAG_EMBEDDED_DATA_LIB_OVERRIDE] {
        if main.ids[src].flag & flag != 0 {
            main.ids[dst].flag |= flag;
        } else {
            main.ids[dst].flag &= !flag;
        }
    }
    if main.ids[src].override_library.is_none() {
        if main.ids[dst].override_library.is_some() {
            lib_override_library_free(main, dst, true);
        }
        return;
    }
    if main.ids[dst].override_library.is_some() {
        lib_override_library_clear(main, dst, true);
    } else {
        lib_override_library_init(main, dst, None);
    }
    let (reference, root, flag, properties) = {
        let ov = main.ids[src].override_library.as_ref().unwrap();
        (ov.reference, ov.hierarchy_root, ov.flag, ov.properties.clone())
    };
    if let Some(r) = reference {
        main.ids[r].users += 1;
    }
    let ov = main.ids[dst].override_library.as_mut().unwrap();
    ov.reference = reference;
    ov.hierarchy_root = root;
    ov.flag = flag;
    if full {
        ov.properties = properties;
    }
    ov.rna_path_map = None;
    main.ids[dst].tag &= !ID_TAG_LIBOVERRIDE_REFOK;
}

pub fn is_overridable_library_hierarchy(main: &Main, id: IdIndex) -> bool {
    let item = &main.ids[id];
    item.is_linked()
        && !item.is_missing()
        && item.flag & ID_FLAG_EMBEDDED_DATA == 0
        && item.type_flags & IDTYPE_FLAGS_NO_LIBLINKING == 0
        && item.code != ID_SCE
}

fn unique_name(main: &Main, code: i16, lib: Option<IdIndex>, wanted: &str, skip: IdIndex) -> String {
    let taken = |name: &str| {
        main.ids.iter().enumerate().any(|(i, id)| {
            i != skip && !id.deleted && id.code == code && id.lib == lib && id.name == name
        })
    };
    if !taken(wanted) {
        return wanted.to_string();
    }
    for n in 1.. {
        let candidate = format!("{wanted}.{n:03}");
        if !taken(&candidate) {
            return candidate;
        }
    }
    unreachable!()
}

/// Create a local override copy of a linked reference ID.
pub fn lib_override_library_create_from(
    main: &mut Main,
    owner_library: Option<IdIndex>,
    reference: IdIndex,
) -> IdIndex {
    let mut local = main.ids[reference].clone();
    local.lib = owner_library;
    local.override_library = None;
    local.flag &= !(ID_FLAG_LIB_OVERRIDE_REAL | ID_FLAG_EMBEDDED_DATA_LIB_OVERRIDE);
    local.users = 0;
    local.newid = None;
    local.deleted = false;
    let local_index = main.add(local);
    // Keep the reference name when possible, else a unique variant.
    let wanted = main.ids[reference].name.clone();
    let name = unique_name(main, main.ids[local_index].code, owner_library, &wanted, local_index);
    main.ids[local_index].name = name;
    lib_override_library_init(main, local_index, Some(reference));
    // Shape keys are virtual overrides of their owner.
    if let Some(key) = main.ids[local_index].shape_key {
        main.ids[key].flag |= ID_FLAG_EMBEDDED_DATA_LIB_OVERRIDE;
    }
    local_index
}

pub fn lib_override_library_is_user_edited(main: &Main, id: IdIndex) -> bool {
    if !main.ids[id].is_override_real() {
        return false;
    }
    let ov = main.ids[id].override_library.as_ref().unwrap();
    ov.properties.iter().flat_map(|p| &p.operations).any(|operation| {
        operation.flag & op_flag::IDPOINTER_MATCH_REFERENCE == 0
            && operation.operation != op::NOOP
    })
}

pub fn lib_override_library_is_system_defined(main: &Main, id: IdIndex) -> bool {
    if !main.ids[id].is_override() {
        return false;
    }
    let (owner, _) = lib_override_library_get(main, id);
    main.ids[owner]
        .override_library
        .as_ref()
        .is_some_and(|ov| ov.flag & LIBOVERRIDE_FLAG_SYSTEM_DEFINED != 0)
}

/// Is the overridden property driven by an animation curve?
pub fn lib_override_library_property_is_animated(
    main: &Main,
    id: IdIndex,
    rna_path: &str,
    rnaprop_index: i32,
) -> bool {
    // Strip a trailing [index] token before matching curve paths.
    let base = match rna_path.rfind('[') {
        Some(i) if rna_path.ends_with(']') => &rna_path[..i],
        _ => rna_path,
    };
    main.ids[id]
        .fcurves
        .iter()
        .any(|(path, index)| path == base && (*index == rnaprop_index || *index == 0))
}

pub fn lib_override_library_is_hierarchy_leaf(main: &Main, id: IdIndex) -> bool {
    if !main.ids[id].is_override_real() {
        return false;
    }
    let root = main.ids[id].override_library.as_ref().unwrap().hierarchy_root;
    !main.ids[id].links.iter().any(|link| {
        link.cb_flag & cb::LOOPBACK == 0
            && link.target.is_some_and(|t| {
                main.ids[t].is_override_real()
                    && main.ids[t].override_library.as_ref().unwrap().hierarchy_root == root
            })
    })
}

pub fn lib_override_id_tag_on_deg_tag_from_user(main: &mut Main, id: IdIndex) {
    if main.ids[id].is_linked() || !main.ids[id].is_override() {
        return;
    }
    main.ids[id].tag |= ID_TAG_LIBOVERRIDE_AUTOREFRESH;
}

// ------------------------------------------------------- property ops -----

fn ensure_rna_path_map(ov: &mut OverrideLibrary) -> &mut HashMap<String, usize> {
    if ov.rna_path_map.is_none() {
        ov.rna_path_map = Some(
            ov.properties
                .iter()
                .enumerate()
                .map(|(i, p)| (p.rna_path.clone(), i))
                .collect(),
        );
    }
    ov.rna_path_map.as_mut().unwrap()
}

pub fn lib_override_library_property_find(
    main: &mut Main,
    local: IdIndex,
    rna_path: &str,
) -> Option<usize> {
    let ov = main.ids[local].override_library.as_mut()?;
    ensure_rna_path_map(ov).get(rna_path).copied()
}

/// Find or create a property; returns `(index, created)`.
pub fn lib_override_library_property_get(
    main: &mut Main,
    local: IdIndex,
    rna_path: &str,
) -> (usize, bool) {
    if let Some(index) = lib_override_library_property_find(main, local, rna_path) {
        return (index, false);
    }
    let ov = main.ids[local].override_library.as_mut().expect("no override data");
    ov.properties.push(Property { rna_path: rna_path.to_string(), ..Default::default() });
    let index = ov.properties.len() - 1;
    ensure_rna_path_map(ov).insert(rna_path.to_string(), index);
    (index, true)
}

pub fn lib_override_library_property_delete(main: &mut Main, local: IdIndex, index: usize) {
    if let Some(ov) = &mut main.ids[local].override_library {
        if index < ov.properties.len() {
            ov.properties.remove(index);
            ov.rna_path_map = None;
        }
    }
}

pub fn lib_override_library_property_search_and_delete(
    main: &mut Main,
    local: IdIndex,
    rna_path: &str,
) -> bool {
    match lib_override_library_property_find(main, local, rna_path) {
        Some(index) => {
            lib_override_library_property_delete(main, local, index);
            true
        }
        None => false,
    }
}

pub fn lib_override_library_property_rna_path_change(
    main: &mut Main,
    local: IdIndex,
    old_path: &str,
    new_path: &str,
) -> bool {
    let Some(index) = lib_override_library_property_find(main, local, old_path) else {
        return false;
    };
    if lib_override_library_property_find(main, local, new_path).is_some() {
        return false;
    }
    let ov = main.ids[local].override_library.as_mut().unwrap();
    ov.properties[index].rna_path = new_path.to_string();
    ov.rna_path_map = None;
    true
}

fn operation_matches(operation: &Operation, query: &Operation) -> bool {
    operation.operation == query.operation
        && operation.subitem_reference_name == query.subitem_reference_name
        && operation.subitem_local_name == query.subitem_local_name
        && operation.subitem_reference_index == query.subitem_reference_index
        && operation.subitem_local_index == query.subitem_local_index
        && (operation.flag & op_flag::IDPOINTER_ITEM_USE_ID == 0
            || (operation.subitem_reference_id == query.subitem_reference_id
                && operation.subitem_local_id == query.subitem_local_id))
}

pub fn lib_override_library_property_operation_find(
    main: &Main,
    local: IdIndex,
    property: usize,
    query: &Operation,
) -> Option<usize> {
    main.ids[local]
        .override_library
        .as_ref()?
        .properties
        .get(property)?
        .operations
        .iter()
        .position(|operation| operation_matches(operation, query))
}

/// Find or create an operation matching `query`; `(index, created)`.
pub fn lib_override_library_property_operation_get(
    main: &mut Main,
    local: IdIndex,
    property: usize,
    query: Operation,
) -> (usize, bool) {
    if let Some(index) =
        lib_override_library_property_operation_find(main, local, property, &query)
    {
        return (index, false);
    }
    let ov = main.ids[local].override_library.as_mut().expect("no override data");
    ov.properties[property].operations.push(query);
    (ov.properties[property].operations.len() - 1, true)
}

pub fn lib_override_library_property_operation_delete(
    main: &mut Main,
    local: IdIndex,
    property: usize,
    operation: usize,
) {
    if let Some(ov) = &mut main.ids[local].override_library {
        if let Some(prop) = ov.properties.get_mut(property) {
            if operation < prop.operations.len() {
                prop.operations.remove(operation);
            }
        }
    }
}

pub fn lib_override_library_property_operation_ui_info_set(
    operation: &mut Operation,
    label: Option<&str>,
    tooltip: Option<&str>,
) {
    operation.label = label.map(str::to_string);
    operation.tooltip = tooltip.map(str::to_string);
}

/// Validate sub-item operands for the operation kind.
pub fn lib_override_library_property_operation_operands_validate(operation: &Operation) -> bool {
    match operation.operation {
        op::NOOP | op::REPLACE | op::ADD | op::SUBTRACT | op::MULTIPLY | op::CUSTOM => true,
        op::INSERT_AFTER | op::INSERT_BEFORE => {
            operation.subitem_local_name.is_some()
                || operation.subitem_local_index >= 0
                || operation.subitem_local_id.is_some()
        }
        _ => false,
    }
}

pub fn operation_as_string(operation: i16) -> &'static str {
    match operation {
        op::NOOP => "NoOp",
        op::REPLACE => "Replace",
        op::ADD => "Add",
        op::SUBTRACT => "Subtract",
        op::MULTIPLY => "Multiply",
        op::INSERT_AFTER => "Insert After",
        op::INSERT_BEFORE => "Insert Before",
        op::CUSTOM => "Custom",
        _ => "Unknown",
    }
}

pub fn lib_override_debug_print(main: &Main, local: IdIndex, intro: Option<&str>) -> String {
    let mut out = String::new();
    let prefix = if let Some(intro) = intro {
        out.push_str(intro);
        out.push('\n');
        "\t"
    } else {
        ""
    };
    if let Some(ov) = &main.ids[local].override_library {
        for property in &ov.properties {
            out.push_str(&format!(
                "{prefix}{} [{}]\n",
                property.rna_path,
                if property.tag & prop_tag::UNUSED != 0 { " UNUSED " } else { "" }
            ));
            for operation in &property.operations {
                out.push_str(&format!(
                    "{prefix}{prefix}{} [{}] ",
                    operation_as_string(operation.operation),
                    if operation.tag & prop_tag::UNUSED != 0 { " UNUSED " } else { "" }
                ));
                if operation.flag & op_flag::IDPOINTER_MATCH_REFERENCE != 0 {
                    out.push_str("[ MATCH_REF ] ");
                }
                if operation.subitem_reference_name.is_some()
                    || operation.subitem_local_name.is_some()
                {
                    out.push_str(&format!(
                        "({:?} -> {:?})",
                        operation.subitem_reference_name, operation.subitem_local_name
                    ));
                } else if operation.subitem_reference_index >= 0
                    || operation.subitem_local_index >= 0
                {
                    out.push_str(&format!(
                        "({} -> {})",
                        operation.subitem_reference_index, operation.subitem_local_index
                    ));
                }
                out.push('\n');
            }
        }
    }
    out
}

// ------------------------------------------------------ hierarchy create --

/// Create overrides for a reference hierarchy: the root plus every
/// linked ID reachable through overridable / hierarchy-default links.
/// Existing overrides are reused. Returns the root override.
pub fn lib_override_library_create_from_tag(
    main: &mut Main,
    reference_root: IdIndex,
    owner_library: Option<IdIndex>,
) -> Option<IdIndex> {
    if !is_overridable_library_hierarchy(main, reference_root) {
        return None;
    }
    // Collect the reference hierarchy first (breadth-first).
    let mut hierarchy: Vec<IdIndex> = vec![reference_root];
    let mut seen: HashSet<IdIndex> = HashSet::from([reference_root]);
    let mut cursor = 0;
    while cursor < hierarchy.len() {
        let current = hierarchy[cursor];
        cursor += 1;
        for link in main.ids[current].links.clone() {
            if link.cb_flag & (cb::LOOPBACK | cb::EMBEDDED | cb::OVERRIDE_LIBRARY_NOT_OVERRIDABLE)
                != 0
            {
                continue;
            }
            if let Some(target) = link.target {
                if main.ids[target].is_linked()
                    && is_overridable_library_hierarchy(main, target)
                    && seen.insert(target)
                {
                    hierarchy.push(target);
                }
            }
        }
    }
    // Create (or reuse) an override for each, root first.
    let mut mapping: HashMap<IdIndex, IdIndex> = HashMap::new();
    for &reference in &hierarchy {
        let local = match main.find_override_of(reference) {
            Some(existing) if main.ids[existing].lib == owner_library => existing,
            _ => lib_override_library_create_from(main, owner_library, reference),
        };
        mapping.insert(reference, local);
        main.ids[reference].newid = Some(local);
    }
    let root = mapping[&reference_root];
    // Wire hierarchy roots and remap intra-hierarchy links to overrides;
    // the root is user-facing, the rest stay system-defined.
    for &reference in &hierarchy {
        let local = mapping[&reference];
        if let Some(ov) = &mut main.ids[local].override_library {
            ov.hierarchy_root = Some(root);
            if local == root {
                ov.flag &= !LIBOVERRIDE_FLAG_SYSTEM_DEFINED;
            }
        }
        for link in &mut main.ids[local].links {
            if let Some(target) = link.target {
                if let Some(&mapped) = mapping.get(&target) {
                    if link.cb_flag & cb::OVERRIDE_LIBRARY_NOT_OVERRIDABLE == 0 {
                        link.target = Some(mapped);
                    }
                }
            }
        }
        // ID-pointer values inside the hierarchy follow the same remap.
        for value in main.ids[local].values.values_mut() {
            if let Value::IdPtr(Some(target)) = value {
                if let Some(&mapped) = mapping.get(target) {
                    *target = mapped;
                }
            }
        }
    }
    Some(root)
}

/// Single-ID override creation, optionally remapping tagged local usages.
pub fn lib_override_library_create_from_id(
    main: &mut Main,
    reference: IdIndex,
    do_tagged_remap: bool,
) -> Option<IdIndex> {
    let root = lib_override_library_create_from_tag(main, reference, None)?;
    if do_tagged_remap {
        for id in &mut main.ids {
            if id.deleted || id.tag & ID_TAG_DOIT == 0 || id.is_linked() {
                continue;
            }
            for link in &mut id.links {
                if link.target == Some(reference)
                    && link.cb_flag & cb::OVERRIDE_LIBRARY_REFERENCE == 0
                {
                    link.target = Some(root);
                }
            }
        }
    }
    Some(root)
}

/// Full creation entry point; `instance_hint` must be a local object or
/// collection when given.
pub fn lib_override_library_create(
    main: &mut Main,
    reference_root: IdIndex,
    instance_hint: Option<IdIndex>,
) -> Option<IdIndex> {
    if let Some(hint) = instance_hint {
        if main.ids[hint].is_linked() {
            return None;
        }
    }
    let root = lib_override_library_create_from_tag(main, reference_root, None)?;
    if let Some(hint) = instance_hint {
        // The hint now instances the override instead of the reference.
        for link in &mut main.ids[hint].links {
            if link.target == Some(reference_root) {
                link.target = Some(root);
            }
        }
    }
    Some(root)
}

// --------------------------------------------------------- root ensure ----

/// Connected groups of overrides (through links), each group's root
/// being the member no other member links to (or the first member).
pub fn lib_override_library_main_hierarchy_root_ensure(main: &mut Main) {
    let overrides: Vec<IdIndex> = (0..main.ids.len())
        .filter(|&i| !main.ids[i].deleted && main.ids[i].is_override_real())
        .collect();
    let override_set: HashSet<IdIndex> = overrides.iter().copied().collect();
    let mut assigned: HashSet<IdIndex> = HashSet::new();
    for &start in &overrides {
        if assigned.contains(&start) {
            continue;
        }
        if main.ids[start].override_library.as_ref().unwrap().flag
            & LIBOVERRIDE_FLAG_NO_HIERARCHY
            != 0
        {
            if let Some(ov) = &mut main.ids[start].override_library {
                ov.hierarchy_root = Some(start);
            }
            assigned.insert(start);
            continue;
        }
        // Flood-fill the connected component.
        let mut group = vec![start];
        let mut in_group: HashSet<IdIndex> = HashSet::from([start]);
        let mut cursor = 0;
        while cursor < group.len() {
            let current = group[cursor];
            cursor += 1;
            for link in main.ids[current].links.clone() {
                if let Some(target) = link.target {
                    if override_set.contains(&target) && in_group.insert(target) {
                        group.push(target);
                    }
                }
            }
            // Reverse links connect the group too.
            for &other in &overrides {
                if !in_group.contains(&other)
                    && main.ids[other].links.iter().any(|l| l.target == Some(current))
                {
                    in_group.insert(other);
                    group.push(other);
                }
            }
        }
        let referenced: HashSet<IdIndex> = group
            .iter()
            .flat_map(|&i| main.ids[i].links.iter().filter_map(|l| l.target))
            .filter(|t| in_group.contains(t))
            .collect();
        let root = group
            .iter()
            .copied()
            .find(|i| !referenced.contains(i))
            .unwrap_or(start);
        for &member in &group {
            if let Some(ov) = &mut main.ids[member].override_library {
                ov.hierarchy_root = Some(root);
            }
            assigned.insert(member);
        }
    }
}

/// Depth of each library in the parent chain (temp_index), indirect
/// libraries first when sorted ascending by this index.
pub fn lib_override_libraries_index_define(main: &mut Main) -> Vec<IdIndex> {
    let libraries: Vec<IdIndex> =
        (0..main.ids.len()).filter(|&i| main.ids[i].code == ID_LI).collect();
    for &lib in &libraries {
        let mut depth = 0;
        let mut cursor = main.ids[lib].parent_library;
        let mut guard: HashSet<IdIndex> = HashSet::from([lib]);
        while let Some(parent) = cursor {
            if !guard.insert(parent) {
                break;
            }
            depth += 1;
            cursor = main.ids[parent].parent_library;
        }
        main.ids[lib].temp_index = depth;
    }
    let mut sorted = libraries;
    sorted.sort_by_key(|&lib| std::cmp::Reverse(main.ids[lib].temp_index));
    sorted
}

// ------------------------------------------------- validate / status ------

/// Structural validation; returns problems found (empty when valid).
pub fn lib_override_library_validate(main: &Main, local: IdIndex) -> Vec<String> {
    let mut problems = Vec::new();
    let id = &main.ids[local];
    let Some(ov) = &id.override_library else {
        if id.flag & ID_FLAG_LIB_OVERRIDE_REAL != 0 {
            problems.push(format!("{} flagged override but has no override data", id.name));
        }
        return problems;
    };
    match ov.reference {
        None => problems.push(format!("{} override has no reference", id.name)),
        Some(reference) => {
            if !main.ids[reference].is_linked() {
                problems.push(format!("{} reference is not linked", id.name));
            }
            if main.ids[reference].code != id.code {
                problems.push(format!("{} reference type mismatch", id.name));
            }
        }
    }
    let mut paths: HashSet<&str> = HashSet::new();
    for property in &ov.properties {
        if property.rna_path.is_empty() {
            problems.push(format!("{} has property with empty RNA path", id.name));
        }
        if !paths.insert(&property.rna_path) {
            problems.push(format!("{} duplicate property {}", id.name, property.rna_path));
        }
        for operation in &property.operations {
            if !lib_override_library_property_operation_operands_validate(operation) {
                problems.push(format!(
                    "{} invalid operation {} on {}",
                    id.name,
                    operation_as_string(operation.operation),
                    property.rna_path
                ));
            }
        }
    }
    problems
}

pub fn lib_override_library_main_validate(main: &Main) -> Vec<String> {
    (0..main.ids.len())
        .filter(|&i| main.ids[i].is_override())
        .flat_map(|i| lib_override_library_validate(main, i))
        .collect()
}

fn values_match_reference(main: &Main, local: IdIndex) -> bool {
    let Some(reference) =
        main.ids[local].override_library.as_ref().and_then(|o| o.reference)
    else {
        return false;
    };
    if main.ids[reference].is_missing() {
        return false;
    }
    // Every local value either equals the reference or is covered by an
    // override operation.
    let covered: HashSet<&str> = main.ids[local]
        .override_library
        .as_ref()
        .unwrap()
        .properties
        .iter()
        .map(|p| p.rna_path.as_str())
        .collect();
    main.ids[local].values.iter().all(|(path, value)| {
        covered.contains(path.as_str())
            || main.ids[reference].values.get(path) == Some(value)
    })
}

/// Check local side still matches its reference; maintains REFOK tag.
pub fn lib_override_library_status_check_local(main: &mut Main, local: IdIndex) -> bool {
    let ok = main.ids[local].is_override_real() && values_match_reference(main, local);
    if ok {
        main.ids[local].tag |= ID_TAG_LIBOVERRIDE_REFOK;
    } else {
        main.ids[local].tag &= !ID_TAG_LIBOVERRIDE_REFOK;
    }
    ok
}

pub fn lib_override_library_status_check_reference(main: &mut Main, local: IdIndex) -> bool {
    let reference_ok = main.ids[local]
        .override_library
        .as_ref()
        .and_then(|o| o.reference)
        .is_some_and(|r| main.ids[r].is_linked() && !main.ids[r].is_missing());
    if !reference_ok {
        main.ids[local].tag &= !ID_TAG_LIBOVERRIDE_REFOK;
    }
    reference_ok
}

// ------------------------------------------- operations create/restore ----

pub mod report_flag {
    pub const OPERATIONS_CREATED: u32 = 1 << 0;
    pub const OPERATIONS_RESTORED: u32 = 1 << 1;
    pub const MISSING_REFERENCE: u32 = 1 << 2;
}

/// Diff local values against the reference, (re)creating operations.
/// Properties that no longer differ are tagged unused for cleanup.
pub fn lib_override_library_operations_create(main: &mut Main, local: IdIndex) -> u32 {
    if !main.ids[local].is_override_real() {
        return 0;
    }
    let reference = main.ids[local].override_library.as_ref().unwrap().reference.unwrap();
    if main.ids[reference].is_missing() {
        return report_flag::MISSING_REFERENCE;
    }
    let reference_values = main.ids[reference].values.clone();
    let local_values = main.ids[local].values.clone();
    // Tag everything unused first; differing paths get fresh operations.
    if let Some(ov) = &mut main.ids[local].override_library {
        for property in &mut ov.properties {
            property.tag |= prop_tag::UNUSED;
            for operation in &mut property.operations {
                operation.tag |= prop_tag::UNUSED;
            }
        }
    }
    let mut flags = 0;
    let mut paths: Vec<&String> = local_values.keys().collect();
    paths.sort();
    for path in paths {
        let value = &local_values[path];
        if reference_values.get(path) == Some(value) {
            continue;
        }
        let (index, _) = lib_override_library_property_get(main, local, path);
        let ov = main.ids[local].override_library.as_mut().unwrap();
        let property = &mut ov.properties[index];
        property.tag &= !prop_tag::UNUSED;
        // Numeric differences become additive operations where sensible.
        let operation = match (reference_values.get(path), value) {
            (Some(Value::Float(r)), Value::Float(l)) => Operation {
                operation: op::ADD,
                local_value: Some(Value::Float(l - r)),
                ..Default::default()
            },
            (Some(Value::Int(r)), Value::Int(l)) => Operation {
                operation: op::ADD,
                local_value: Some(Value::Int(l - r)),
                ..Default::default()
            },
            _ => Operation::replace(value.clone()),
        };
        // Preserve mandatory/locked operations already present.
        let kept: Vec<Operation> = property
            .operations
            .iter()
            .filter(|o| o.flag & (op_flag::MANDATORY | op_flag::LOCKED) != 0)
            .cloned()
            .collect();
        property.operations = kept;
        property.operations.push(operation);
        flags |= report_flag::OPERATIONS_CREATED;
    }
    flags
}

pub fn lib_override_library_main_operations_create(main: &mut Main) -> u32 {
    let mut flags = 0;
    for i in 0..main.ids.len() {
        if main.ids[i].is_override_real() {
            flags |= lib_override_library_operations_create(main, i);
        }
    }
    flags
}

/// Apply stored operations onto a fresh copy of the reference values.
pub fn lib_override_library_operations_restore(main: &mut Main, local: IdIndex) -> u32 {
    if !main.ids[local].is_override_real() {
        return 0;
    }
    let reference = main.ids[local].override_library.as_ref().unwrap().reference.unwrap();
    if main.ids[reference].is_missing() {
        return report_flag::MISSING_REFERENCE;
    }
    let mut values = main.ids[reference].values.clone();
    let properties = main.ids[local].override_library.as_ref().unwrap().properties.clone();
    for property in &properties {
        for operation in &property.operations {
            apply_operation(&mut values, &property.rna_path, operation);
        }
    }
    main.ids[local].values = values;
    report_flag::OPERATIONS_RESTORED
}

fn apply_operation(values: &mut HashMap<String, Value>, path: &str, operation: &Operation) {
    match operation.operation {
        op::REPLACE => {
            if let Some(value) = &operation.local_value {
                values.insert(path.to_string(), value.clone());
            }
        }
        op::ADD | op::SUBTRACT | op::MULTIPLY => {
            let sign = if operation.operation == op::SUBTRACT { -1.0 } else { 1.0 };
            match (values.get(path).cloned(), &operation.local_value) {
                (Some(Value::Float(base)), Some(Value::Float(delta))) => {
                    let new = if operation.operation == op::MULTIPLY {
                        base * delta
                    } else {
                        base + sign * delta
                    };
                    values.insert(path.to_string(), Value::Float(new));
                }
                (Some(Value::Int(base)), Some(Value::Int(delta))) => {
                    let new = if operation.operation == op::MULTIPLY {
                        base * delta
                    } else {
                        base + (sign as i64) * delta
                    };
                    values.insert(path.to_string(), Value::Int(new));
                }
                _ => {}
            }
        }
        op::INSERT_AFTER | op::INSERT_BEFORE => {
            if let (Some(Value::Items(items)), Some(name)) =
                (values.get_mut(path), &operation.subitem_local_name)
            {
                let anchor = operation
                    .subitem_reference_name
                    .as_ref()
                    .and_then(|a| items.iter().position(|i| i == a));
                let at = match (anchor, operation.operation) {
                    (Some(i), op::INSERT_AFTER) => i + 1,
                    (Some(i), _) => i,
                    (None, op::INSERT_AFTER) => items.len(),
                    (None, _) => 0,
                };
                if !items.contains(name) {
                    items.insert(at, name.clone());
                }
            }
        }
        _ => {}
    }
}

pub fn lib_override_library_main_operations_restore(main: &mut Main) -> u32 {
    let mut flags = 0;
    for i in 0..main.ids.len() {
        if main.ids[i].is_override_real() {
            flags |= lib_override_library_operations_restore(main, i);
        }
    }
    flags
}

/// Reset an override to its reference state.
pub fn lib_override_library_id_reset(
    main: &mut Main,
    local: IdIndex,
    do_reset_system_override: bool,
) {
    if !main.ids[local].is_override_real() {
        return;
    }
    if !do_reset_system_override && lib_override_library_is_system_defined(main, local) {
        return;
    }
    let reference = main.ids[local].override_library.as_ref().unwrap().reference.unwrap();
    main.ids[local].values = main.ids[reference].values.clone();
    if let Some(ov) = &mut main.ids[local].override_library {
        ov.properties.clear();
        ov.rna_path_map = None;
    }
    main.ids[local].tag |= ID_TAG_LIBOVERRIDE_REFOK;
}

pub fn lib_override_library_id_hierarchy_reset(
    main: &mut Main,
    root: IdIndex,
    do_reset_system_override: bool,
) {
    let hierarchy_root = main.ids[root]
        .override_library
        .as_ref()
        .and_then(|o| o.hierarchy_root)
        .unwrap_or(root);
    for i in 0..main.ids.len() {
        if main.ids[i].is_override_real()
            && main.ids[i].override_library.as_ref().unwrap().hierarchy_root
                == Some(hierarchy_root)
        {
            lib_override_library_id_reset(main, i, do_reset_system_override);
        }
    }
}

// ------------------------------------------------------ tagging/cleanup ---

pub fn lib_override_library_operations_tag(property: &mut Property, tag: i16, do_set: bool) {
    if do_set {
        property.tag |= tag;
    } else {
        property.tag &= !tag;
    }
    for operation in &mut property.operations {
        if do_set {
            operation.tag |= tag;
        } else {
            operation.tag &= !tag;
        }
    }
}

pub fn lib_override_library_properties_tag(main: &mut Main, local: IdIndex, tag: i16, do_set: bool) {
    if let Some(ov) = &mut main.ids[local].override_library {
        for property in &mut ov.properties {
            lib_override_library_operations_tag(property, tag, do_set);
        }
    }
}

pub fn lib_override_library_main_tag(main: &mut Main, tag: i16, do_set: bool) {
    for i in 0..main.ids.len() {
        if main.ids[i].is_override() {
            lib_override_library_properties_tag(main, i, tag, do_set);
        }
    }
}

pub fn lib_override_library_id_unused_cleanup(main: &mut Main, local: IdIndex) {
    if !main.ids[local].is_override_real() {
        return;
    }
    let ov = main.ids[local].override_library.as_mut().unwrap();
    ov.properties.retain_mut(|property| {
        if property.tag & prop_tag::UNUSED != 0 {
            return false;
        }
        property.operations.retain(|o| o.tag & prop_tag::UNUSED == 0);
        !property.operations.is_empty()
    });
    ov.rna_path_map = None;
}

pub fn lib_override_library_main_unused_cleanup(main: &mut Main) {
    for i in 0..main.ids.len() {
        if main.ids[i].is_override() {
            lib_override_library_id_unused_cleanup(main, i);
        }
    }
}

// ---------------------------------------------------------------- update --

/// Re-apply an override over fresh reference data (ancestors first).
pub fn lib_override_library_update(
    main: &mut Main,
    local: IdIndex,
    report: &mut OverrideReport,
) {
    if !main.ids[local].is_override_real() {
        return;
    }
    let reference = main.ids[local].override_library.as_ref().unwrap().reference.unwrap();
    if main.ids[reference].is_missing() {
        return; // keep local data until the library is fixed
    }
    if main.ids[reference].override_library.is_some()
        && main.ids[reference].tag & ID_TAG_LIBOVERRIDE_REFOK == 0
    {
        lib_override_library_update(main, reference, report);
    }
    let saved_values = main.ids[local].values.clone();
    lib_override_library_operations_restore(main, local);
    // Values with no operation and no reference counterpart are local
    // additions; upstream keeps them through the apply pass.
    for (path, value) in saved_values {
        main.ids[local].values.entry(path).or_insert(value);
    }
    object_posemode_transfer(main, local, local);
    if main.ids[local].code == ID_AR {
        for id in &mut main.ids {
            if id.code == ID_OB && id.has_pose && id.is_armature_object {
                id.pose_recalc = true;
            }
        }
    }
    main.ids[local].tag |= ID_TAG_LIBOVERRIDE_REFOK;
    report.deg_tagged.push(local);
    report.deg_relations_tagged = true;
}

pub fn lib_override_library_main_update(main: &mut Main) -> OverrideReport {
    let mut report = OverrideReport::default();
    for i in 0..main.ids.len() {
        if main.ids[i].override_library.is_some() {
            lib_override_library_update(main, i, &mut report);
        }
    }
    report
}

// ------------------------------------------------- delete / make local ----

/// Delete an override hierarchy, remapping local usages to references.
pub fn lib_override_library_delete(main: &mut Main, root: IdIndex) {
    debug_assert!(main.ids[root].is_override_real());
    let hierarchy_root = main.ids[root]
        .override_library
        .as_ref()
        .unwrap()
        .hierarchy_root
        .unwrap_or(root);
    let group: Vec<IdIndex> = (0..main.ids.len())
        .filter(|&i| {
            main.ids[i].is_override_real()
                && main.ids[i].override_library.as_ref().unwrap().hierarchy_root
                    == Some(hierarchy_root)
        })
        .collect();
    let group_set: HashSet<IdIndex> = group.iter().copied().collect();
    let references: HashMap<IdIndex, Option<IdIndex>> = group
        .iter()
        .map(|&member| {
            (member, main.ids[member].override_library.as_ref().unwrap().reference)
        })
        .collect();
    for (index, id) in main.ids.iter_mut().enumerate() {
        if id.is_linked() || group_set.contains(&index) {
            continue;
        }
        for link in &mut id.links {
            if let Some(target) = link.target {
                if let Some(reference) = references.get(&target) {
                    link.target = *reference;
                }
            }
        }
    }
    for member in group {
        lib_override_library_free(main, member, true);
        main.ids[member].flag &= !ID_FLAG_LIB_OVERRIDE_REAL;
        main.ids[member].deleted = true;
        main.ids[member].tag &= !ID_TAG_DOIT;
    }
}

pub fn lib_override_flag_subdata_local(main: &mut Main, id: IdIndex) {
    debug_assert!(!main.ids[id].is_linked());
    main.ids[id].subdata_local_items = main.ids[id].subdata_items;
}

pub fn lib_override_library_make_local(main: &mut Main, id: IdIndex, ensure_roots: bool) {
    if main.ids[id].is_override_virtual() {
        main.ids[id].flag &= !ID_FLAG_EMBEDDED_DATA_LIB_OVERRIDE;
        return;
    }
    if main.ids[id].override_library.is_some() {
        lib_override_library_free(main, id, true);
    }
    main.ids[id].flag &= !ID_FLAG_LIB_OVERRIDE_REAL;
    if let Some(key) = main.ids[id].shape_key {
        main.ids[key].flag &= !ID_FLAG_EMBEDDED_DATA_LIB_OVERRIDE;
    }
    for other in &mut main.ids {
        if other.embedded_owner == Some(id) {
            other.flag &= !ID_FLAG_EMBEDDED_DATA_LIB_OVERRIDE;
        }
    }
    if !main.ids[id].is_linked() {
        lib_override_flag_subdata_local(main, id);
    }
    if ensure_roots {
        lib_override_library_main_hierarchy_root_ensure(main);
    }
}

pub fn lib_override_library_id_is_user_deletable(main: &Main, id: IdIndex) -> bool {
    if main.ids[id].code != ID_OB {
        return true;
    }
    !main.ids.iter().any(|collection| {
        collection.code == ID_GR
            && collection.is_override()
            && collection.collection_objects.contains(&id)
    })
}

// ---------------------------------------------------------------- resync --

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ResyncReport {
    pub resynced: Vec<IdIndex>,
    pub created: Vec<IdIndex>,
    pub leftovers: Vec<IdIndex>,
    pub missing_references: Vec<IdIndex>,
}

/// Resync one override against (possibly reloaded) linked data: find the
/// reference again by type+name+library filepath, recreate hierarchy
/// members that appeared, flag vanished ones as leftovers.
pub fn lib_override_library_resync(main: &mut Main, root: IdIndex) -> ResyncReport {
    let mut report = ResyncReport::default();
    if !main.ids[root].is_override_real() {
        return report;
    }
    let hierarchy_root = main.ids[root]
        .override_library
        .as_ref()
        .unwrap()
        .hierarchy_root
        .unwrap_or(root);
    let members: Vec<IdIndex> = (0..main.ids.len())
        .filter(|&i| {
            main.ids[i].is_override_real()
                && main.ids[i].override_library.as_ref().unwrap().hierarchy_root
                    == Some(hierarchy_root)
        })
        .collect();
    for member in members {
        let reference = main.ids[member].override_library.as_ref().unwrap().reference.unwrap();
        if !main.ids[reference].is_missing() {
            // Reference still there: refresh values from it.
            lib_override_library_operations_restore(main, member);
            main.ids[member].tag &= !ID_TAG_LIBOVERRIDE_NEED_RESYNC;
            report.resynced.push(member);
            continue;
        }
        // Search for a replacement linked ID with same type/name/library.
        let (code, name, lib_path) = {
            let r = &main.ids[reference];
            let path = r.lib.map(|l| main.ids[l].filepath.clone()).unwrap_or_default();
            (r.code, r.name.clone(), path)
        };
        let replacement = (0..main.ids.len()).find(|&i| {
            let candidate = &main.ids[i];
            candidate.is_linked()
                && !candidate.is_missing()
                && candidate.code == code
                && candidate.name == name
                && candidate.lib.map(|l| main.ids[l].filepath.clone()).unwrap_or_default()
                    == lib_path
        });
        match replacement {
            Some(new_reference) => {
                main.ids[reference].users -= 1;
                main.ids[new_reference].users += 1;
                if let Some(ov) = &mut main.ids[member].override_library {
                    ov.reference = Some(new_reference);
                }
                lib_override_library_operations_restore(main, member);
                report.resynced.push(member);
            }
            None => {
                if lib_override_library_is_user_edited(main, member) {
                    main.ids[member].flag |= ID_FLAG_LIB_OVERRIDE_RESYNC_LEFTOVER;
                    report.leftovers.push(member);
                }
                report.missing_references.push(member);
            }
        }
    }
    // New hierarchy members in the reference get fresh overrides.
    let root_reference =
        main.ids[hierarchy_root].override_library.as_ref().unwrap().reference.unwrap();
    if !main.ids[root_reference].is_missing() {
        let before: HashSet<IdIndex> =
            (0..main.ids.len()).filter(|&i| main.ids[i].is_override_real()).collect();
        lib_override_library_create_from_tag(main, root_reference, None);
        for i in 0..main.ids.len() {
            if main.ids[i].is_override_real() && !before.contains(&i) {
                report.created.push(i);
            }
        }
        lib_override_library_main_hierarchy_root_ensure(main);
    }
    report
}

/// Resync all overrides, most-indirect libraries first.
pub fn lib_override_library_main_resync(main: &mut Main) -> ResyncReport {
    let _library_order = lib_override_libraries_index_define(main);
    let mut combined = ResyncReport::default();
    let roots: Vec<IdIndex> = (0..main.ids.len())
        .filter(|&i| {
            main.ids[i].is_override_real()
                && main.ids[i].override_library.as_ref().unwrap().hierarchy_root == Some(i)
        })
        .collect();
    for root in roots {
        let report = lib_override_library_resync(main, root);
        combined.resynced.extend(report.resynced);
        combined.created.extend(report.created);
        combined.leftovers.extend(report.leftovers);
        combined.missing_references.extend(report.missing_references);
    }
    combined
}

#[cfg(test)]
mod tests {
    use super::*;

    fn linked(main: &mut Main, code: i16, name: &str, lib: IdIndex) -> IdIndex {
        let mut id = Id::new(code, name);
        id.lib = Some(lib);
        id.tag |= ID_TAG_EXTERN;
        main.add(id)
    }

    fn hierarchy_fixture() -> (Main, IdIndex, IdIndex, IdIndex) {
        let mut main = Main::default();
        let lib = main.add(Id::new(ID_LI, "Lib"));
        let mesh = linked(&mut main, id_code(b'M', b'E'), "Mesh", lib);
        main.ids[mesh].values.insert("vertices".into(), Value::Int(8));
        let object = linked(&mut main, ID_OB, "Object", lib);
        main.ids[object].links = vec![IdLink::user(mesh)];
        main.ids[object].values.insert("location.x".into(), Value::Float(1.0));
        main.ids[object].values.insert("name".into(), Value::Text("Object".into()));
        (main, lib, object, mesh)
    }

    #[test]
    fn create_hierarchy_wires_root_and_links() {
        let (mut main, _lib, object, mesh) = hierarchy_fixture();
        let root = lib_override_library_create(&mut main, object, None).unwrap();
        assert!(main.ids[root].is_override_real());
        assert!(!lib_override_library_is_system_defined(&main, root));
        let mesh_override = main.find_override_of(mesh).unwrap();
        assert!(lib_override_library_is_system_defined(&main, mesh_override));
        assert_eq!(
            main.ids[mesh_override].override_library.as_ref().unwrap().hierarchy_root,
            Some(root)
        );
        assert_eq!(main.ids[root].links[0].target, Some(mesh_override));
        assert!(!lib_override_library_is_hierarchy_leaf(&main, root));
        assert!(lib_override_library_is_hierarchy_leaf(&main, mesh_override));
        assert_eq!(main.ids[object].users, 1);
    }

    #[test]
    fn diff_restore_and_user_edited() {
        let (mut main, _lib, object, _mesh) = hierarchy_fixture();
        let root = lib_override_library_create(&mut main, object, None).unwrap();
        assert!(!lib_override_library_is_user_edited(&main, root));
        main.ids[root].values.insert("location.x".into(), Value::Float(3.5));
        main.ids[root].values.insert("name".into(), Value::Text("Hero".into()));
        let flags = lib_override_library_operations_create(&mut main, root);
        assert!(flags & report_flag::OPERATIONS_CREATED != 0);
        assert!(lib_override_library_is_user_edited(&main, root));
        // Simulate reference change, then restore local edits on top.
        main.ids[object].values.insert("location.x".into(), Value::Float(10.0));
        lib_override_library_operations_restore(&mut main, root);
        assert_eq!(main.ids[root].values["location.x"], Value::Float(12.5));
        assert_eq!(main.ids[root].values["name"], Value::Text("Hero".into()));
        // Reset returns to reference state.
        lib_override_library_id_reset(&mut main, root, false);
        assert_eq!(main.ids[root].values["location.x"], Value::Float(10.0));
        assert!(!lib_override_library_is_user_edited(&main, root));
    }

    #[test]
    fn property_and_operation_management() {
        let (mut main, _lib, object, _mesh) = hierarchy_fixture();
        let root = lib_override_library_create(&mut main, object, None).unwrap();
        let (index, created) =
            lib_override_library_property_get(&mut main, root, "modifiers");
        assert!(created);
        let (again, created_again) =
            lib_override_library_property_get(&mut main, root, "modifiers");
        assert_eq!(index, again);
        assert!(!created_again);
        let insert = Operation {
            operation: op::INSERT_AFTER,
            subitem_reference_name: Some("Bevel".into()),
            subitem_local_name: Some("Subdiv".into()),
            ..Default::default()
        };
        assert!(lib_override_library_property_operation_operands_validate(&insert));
        let (op_index, _) =
            lib_override_library_property_operation_get(&mut main, root, index, insert);
        assert_eq!(op_index, 0);
        assert!(lib_override_library_property_rna_path_change(
            &mut main,
            root,
            "modifiers",
            "modifier_stack"
        ));
        assert!(lib_override_library_property_find(&mut main, root, "modifier_stack").is_some());
        // Unused cleanup removes tagged properties.
        lib_override_library_properties_tag(&mut main, root, prop_tag::UNUSED, true);
        lib_override_library_id_unused_cleanup(&mut main, root);
        assert!(main.ids[root].override_library.as_ref().unwrap().properties.is_empty());
        assert_eq!(operation_as_string(op::INSERT_AFTER), "Insert After");
    }

    #[test]
    fn validate_and_status() {
        let (mut main, _lib, object, _mesh) = hierarchy_fixture();
        let root = lib_override_library_create(&mut main, object, None).unwrap();
        assert!(lib_override_library_validate(&main, root).is_empty());
        assert!(lib_override_library_status_check_local(&mut main, root));
        assert!(main.ids[root].tag & ID_TAG_LIBOVERRIDE_REFOK != 0);
        main.ids[root].values.insert("location.x".into(), Value::Float(9.0));
        assert!(!lib_override_library_status_check_local(&mut main, root));
        assert!(lib_override_library_status_check_reference(&mut main, root));
    }

    #[test]
    fn make_local_and_delete() {
        let (mut main, _lib, object, mesh) = hierarchy_fixture();
        let root = lib_override_library_create(&mut main, object, None).unwrap();
        let mesh_override = main.find_override_of(mesh).unwrap();
        let user = main.add(Id::new(ID_OB, "User"));
        main.ids[user].links = vec![IdLink::user(root)];
        lib_override_library_delete(&mut main, root);
        assert!(main.ids[root].deleted && main.ids[mesh_override].deleted);
        assert_eq!(main.ids[user].links[0].target, Some(object));

        let root2 = lib_override_library_create(&mut main, object, None).unwrap();
        main.ids[root2].subdata_items = 3;
        lib_override_library_make_local(&mut main, root2, true);
        assert!(!main.ids[root2].is_override());
        assert_eq!(main.ids[root2].subdata_local_items, 3);
    }

    #[test]
    fn resync_replaces_missing_reference() {
        let (mut main, lib, object, _mesh) = hierarchy_fixture();
        main.ids[lib].filepath = "/x/lib.blend".into();
        let root = lib_override_library_create(&mut main, object, None).unwrap();
        main.ids[root].values.insert("location.x".into(), Value::Float(2.0));
        lib_override_library_operations_create(&mut main, root);
        // Library reload: old reference missing, a fresh one appears.
        main.ids[object].tag |= ID_TAG_MISSING;
        let fresh = linked(&mut main, ID_OB, "Object", lib);
        main.ids[fresh].values.insert("location.x".into(), Value::Float(5.0));
        main.ids[fresh].values.insert("name".into(), Value::Text("Object".into()));
        let report = lib_override_library_resync(&mut main, root);
        assert!(report.resynced.contains(&root));
        assert_eq!(
            main.ids[root].override_library.as_ref().unwrap().reference,
            Some(fresh)
        );
        assert_eq!(main.ids[root].values["location.x"], Value::Float(6.0));
    }

    #[test]
    fn animated_property_and_deletable() {
        let (mut main, _lib, object, _mesh) = hierarchy_fixture();
        let root = lib_override_library_create(&mut main, object, None).unwrap();
        main.ids[root].fcurves = vec![("location".into(), 0)];
        assert!(lib_override_library_property_is_animated(&main, root, "location[0]", 0));
        assert!(!lib_override_library_property_is_animated(&main, root, "scale[0]", 0));
        assert!(lib_override_library_id_is_user_deletable(&main, root));
        let mut collection = Id::new(ID_GR, "Collection");
        collection.collection_objects = vec![root];
        let collection = main.add(collection);
        lib_override_library_init(&mut main, collection, Some(object));
        assert!(!lib_override_library_id_is_user_deletable(&main, root));
    }
}

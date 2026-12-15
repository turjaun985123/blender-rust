// Rust port of upstream Blender file `source/blender/blenkernel/intern/context.cc` (commit 7d892b4e).
// `bContext`: window-manager + data context, the override store
// (`temp_override`), member lookup chain (Python dict -> store -> region
// -> area -> screen callbacks with recursion guards), and the typed
// `CTX_wm_*` / `CTX_data_*` accessors.
//
// External DNA/RNA objects are reduced to owned value structs / `u64`
// handles; `PointerRNA` carries owner id, RNA type name and data handle.
// Lookup, precedence, clearing and mode-derivation logic is ported as-is.
use std::cell::Cell;
use std::collections::HashMap;
use std::rc::Rc;

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/context.cc";
pub const ORIGINAL_LINES: u32 = 1822;
pub const STATUS: &str = "written-partial: DNA/RNA/WM types reduced to owned structs and u64 handles (RNA type identity by name with a small parent table); Python context dict reduced to a member map with the same override/clearing semantics; depsgraph creation/evaluation reduced to scene-held handle+flags; main-thread check is a context flag; member-access logging produces strings instead of CLG output";

/* ---------------- enums / constants ---------------- */

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CtxLogFlag(pub u8);
impl CtxLogFlag {
    pub const ACCESS: Self = Self(1 << 0);
    pub const HIDE_MISSING: Self = Self(1 << 1);
    pub fn contains(self, o: Self) -> bool { self.0 & o.0 == o.0 }
}
impl std::ops::BitOr for CtxLogFlag {
    type Output = Self;
    fn bitor(self, r: Self) -> Self { Self(self.0 | r.0) }
}

/// `eContextResult` (values are load-bearing in the lookup chain).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum ContextResult {
    Ok = 1,
    MemberNotFound = 0,
    NoData = -1,
}
impl ContextResult {
    pub fn from_i32(v: i32) -> Self {
        match v {
            1 => Self::Ok,
            -1 => Self::NoData,
            _ => Self::MemberNotFound,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ContextDataType {
    #[default]
    Pointer,
    Collection,
    String,
    Property,
    Int64,
}

/// `eContextObjectMode`, in upstream order (index = RNA mode value).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum ContextObjectMode {
    EditMesh = 0,
    EditCurve,
    EditSurface,
    EditText,
    EditArmature,
    EditMetaball,
    EditLattice,
    EditCurves,
    EditGreasePencil,
    EditPointcloud,
    Pose,
    Sculpt,
    PaintWeight,
    PaintVertex,
    PaintTexture,
    Particle,
    Object,
    PaintGpencilLegacy,
    EditGpencilLegacy,
    SculptGpencilLegacy,
    WeightGpencilLegacy,
    VertexGpencilLegacy,
    SculptCurves,
    PaintGreasePencil,
    SculptGreasePencil,
    WeightGreasePencil,
    VertexGreasePencil,
}
pub const CTX_MODE_NUM: i32 = ContextObjectMode::VertexGreasePencil as i32 + 1;
const DATA_MODE_STRINGS: [&str; 27] = [
    "mesh_edit", "curve_edit", "surface_edit", "text_edit", "armature_edit",
    "mball_edit", "lattice_edit", "curves_edit", "grease_pencil_edit",
    "pointcloud_edit", "posemode", "sculpt_mode", "weightpaint",
    "vertexpaint", "imagepaint", "particlemode", "objectmode",
    "greasepencil_paint", "greasepencil_edit", "greasepencil_sculpt",
    "greasepencil_weight", "greasepencil_vertex", "curves_sculpt",
    "grease_pencil_paint", "grease_pencil_sculpt", "grease_pencil_weight",
    "grease_pencil_vertex",
];
pub fn ctx_mode_string(mode: ContextObjectMode) -> &'static str {
    DATA_MODE_STRINGS[mode as usize]
}

/// Object types (`Object.type`) used by mode derivation.
pub mod ob_type {
    pub const EMPTY: i16 = 0;
    pub const MESH: i16 = 1;
    pub const CURVES_LEGACY: i16 = 2;
    pub const SURF: i16 = 3;
    pub const FONT: i16 = 4;
    pub const MBALL: i16 = 5;
    pub const LATTICE: i16 = 22;
    pub const ARMATURE: i16 = 25;
    pub const CURVES: i16 = 27;
    pub const POINTCLOUD: i16 = 28;
    pub const GREASE_PENCIL: i16 = 30;
}
/// Object modes (`eObjectMode`).
pub mod ob_mode {
    pub const OBJECT: i32 = 0;
    pub const EDIT: i32 = 1 << 0;
    pub const SCULPT: i32 = 1 << 1;
    pub const VERTEX_PAINT: i32 = 1 << 2;
    pub const WEIGHT_PAINT: i32 = 1 << 3;
    pub const TEXTURE_PAINT: i32 = 1 << 4;
    pub const PARTICLE_EDIT: i32 = 1 << 5;
    pub const POSE: i32 = 1 << 6;
    pub const EDIT_GPENCIL_LEGACY: i32 = 1 << 7;
    pub const PAINT_GREASE_PENCIL: i32 = 1 << 8;
    pub const SCULPT_GREASE_PENCIL: i32 = 1 << 9;
    pub const WEIGHT_GREASE_PENCIL: i32 = 1 << 10;
    pub const VERTEX_GREASE_PENCIL: i32 = 1 << 11;
    pub const SCULPT_CURVES: i32 = 1 << 12;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpaceType {
    View3d, Text, Console, Image, Properties, File, Seq, Outliner, Nla,
    Node, Graph, Action, Info, UserPref, Clip, TopBar, Spreadsheet, Project,
    Other,
}
pub const RGN_TYPE_WINDOW: i32 = 0;
pub const RGN_TYPE_TEMPORARY: i32 = 3;

/* ---------------- RNA pointer reduction ---------------- */

/// `PointerRNA` reduced: owner ID handle, RNA struct name, data handle,
/// optional display name (for the logging repr).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PointerRna {
    pub owner_id: Option<u64>,
    pub type_name: Option<String>,
    pub data: u64,
    pub name: Option<String>,
}
impl PointerRna {
    pub fn new(owner_id: Option<u64>, type_name: &str, data: u64) -> Self {
        Self { owner_id, type_name: Some(type_name.to_string()), data, name: None }
    }
    pub fn id_pointer(id: u64, type_name: &str) -> Self {
        Self::new(Some(id), type_name, id)
    }
    pub fn is_null(&self) -> bool { self.data == 0 && self.type_name.is_none() }
    pub fn has_type(&self) -> bool { self.type_name.is_some() }
}

/// `RNA_struct_is_a` over a small parent table (full RNA hierarchy lives in
/// the RNA port); unknown types only match themselves.
pub fn rna_struct_is_a(child: &str, parent: &str) -> bool {
    if child == parent {
        return true;
    }
    let mut cur = child;
    loop {
        let next = match cur {
            "Object" | "Scene" | "Collection" | "Image" | "Text" | "Mask"
            | "MovieClip" | "CacheFile" | "WorkSpace" | "Screen" => "ID",
            "Window" | "Area" | "Region" | "ViewLayer" | "LayerCollection"
            | "ObjectBase" | "PoseBone" | "EditBone" | "ToolSettings" => "bpy_struct",
            "ID" => "bpy_struct",
            _ => return false,
        };
        if next == parent {
            return true;
        }
        cur = next;
    }
}

/* ---------------- context store ---------------- */

#[derive(Clone, Debug, PartialEq)]
pub enum StoreValue {
    Pointer(PointerRna),
    Str(String),
    Int(i64),
}
#[derive(Clone, Debug, PartialEq)]
pub struct BContextStoreEntry {
    pub name: String,
    pub value: StoreValue,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BContextStore {
    pub entries: Vec<BContextStoreEntry>,
    pub used: bool,
}

/// `ctx_store_extend`: append a fresh store (copying entries) when the last
/// one is already in use; returns its index.
fn ctx_store_extend(contexts: &mut Vec<BContextStore>) -> usize {
    if contexts.is_empty() {
        contexts.push(BContextStore::default());
    } else if contexts.last().unwrap().used {
        let entries = contexts.last().unwrap().entries.clone();
        contexts.push(BContextStore { entries, used: false });
    }
    contexts.len() - 1
}
pub fn ctx_store_add_ptr(
    contexts: &mut Vec<BContextStore>, name: &str, ptr: PointerRna,
) -> usize {
    let i = ctx_store_extend(contexts);
    contexts[i].entries.push(BContextStoreEntry {
        name: name.to_string(),
        value: StoreValue::Pointer(ptr),
    });
    i
}
pub fn ctx_store_add_string(contexts: &mut Vec<BContextStore>, name: &str, s: &str) -> usize {
    let i = ctx_store_extend(contexts);
    contexts[i].entries.push(BContextStoreEntry {
        name: name.to_string(),
        value: StoreValue::Str(s.to_string()),
    });
    i
}
pub fn ctx_store_add_int(contexts: &mut Vec<BContextStore>, name: &str, value: i64) -> usize {
    let i = ctx_store_extend(contexts);
    contexts[i].entries.push(BContextStoreEntry {
        name: name.to_string(),
        value: StoreValue::Int(value),
    });
    i
}
pub fn ctx_store_add_all(
    contexts: &mut Vec<BContextStore>, context: &BContextStore,
) -> usize {
    let i = ctx_store_extend(contexts);
    contexts[i].entries.extend(context.entries.iter().cloned());
    i
}
/// Reverse-order lookup: later entries shadow earlier ones.
pub fn ctx_store_ptr_lookup<'a>(
    store: &'a BContextStore, name: &str, type_name: Option<&str>,
) -> Option<&'a PointerRna> {
    for entry in store.entries.iter().rev() {
        if entry.name == name {
            if let StoreValue::Pointer(ptr) = &entry.value {
                let ok = match (type_name, &ptr.type_name) {
                    (None, _) => true,
                    (Some(t), Some(pt)) => rna_struct_is_a(pt, t),
                    (Some(_), None) => false,
                };
                if ok {
                    return Some(ptr);
                }
            }
        }
    }
    None
}
pub fn ctx_store_string_lookup<'a>(store: &'a BContextStore, name: &str) -> Option<&'a str> {
    store.entries.iter().rev().find_map(|e| {
        if e.name == name {
            if let StoreValue::Str(s) = &e.value { return Some(s.as_str()); }
        }
        None
    })
}
pub fn ctx_store_int_lookup(store: &BContextStore, name: &str) -> Option<i64> {
    store.entries.iter().rev().find_map(|e| {
        if e.name == name {
            if let StoreValue::Int(v) = e.value { return Some(v); }
        }
        None
    })
}

/* ---------------- data result ---------------- */

#[derive(Clone, Debug, Default)]
pub struct BContextDataResult {
    pub ptr: PointerRna,
    pub list: Vec<PointerRna>,
    pub prop: Option<String>,
    pub index: i32,
    pub str_value: String,
    pub int_value: Option<i64>,
    pub dir: Vec<String>,
    pub result_type: ContextDataType,
}
impl BContextDataResult {
    pub fn data_id_pointer_set(&mut self, id: u64, type_name: &str) {
        self.ptr = PointerRna::id_pointer(id, type_name);
    }
    pub fn data_pointer_set(&mut self, id: Option<u64>, type_name: &str, data: u64) {
        self.ptr = PointerRna::new(id, type_name, data);
    }
    pub fn data_pointer_set_ptr(&mut self, ptr: &PointerRna) { self.ptr = ptr.clone(); }
    pub fn data_id_list_add(&mut self, id: u64, type_name: &str) {
        self.list.push(PointerRna::id_pointer(id, type_name));
    }
    pub fn data_list_add(&mut self, id: Option<u64>, type_name: &str, data: u64) {
        self.list.push(PointerRna::new(id, type_name, data));
    }
    pub fn data_list_add_ptr(&mut self, ptr: &PointerRna) { self.list.push(ptr.clone()); }
    pub fn data_prop_set(&mut self, prop: &str, index: i32) {
        self.prop = Some(prop.to_string());
        self.index = index;
    }
    pub fn data_dir_set(&mut self, dir: Vec<String>) { self.dir = dir; }
    pub fn data_type_set(&mut self, t: ContextDataType) { self.result_type = t; }
    pub fn data_type_get(&self) -> ContextDataType { self.result_type }
}

/// `ctx_result_brief_repr`.
pub fn ctx_result_brief_repr(result: &BContextDataResult) -> String {
    match result.result_type {
        ContextDataType::Pointer => {
            if !result.ptr.is_null() {
                let type_name = result.ptr.type_name.as_deref().unwrap_or("Unknown");
                match &result.ptr.name {
                    Some(name) if !name.is_empty() => {
                        format!("<{type_name}(\"{name}\") at 0x{:x}>", result.ptr.data)
                    }
                    _ => format!("<{type_name} at 0x{:x}>", result.ptr.data),
                }
            } else {
                "None".to_string()
            }
        }
        ContextDataType::Collection => format!("[{} item(s)]", result.list.len()),
        ContextDataType::String => format!("\"{}\"", result.str_value),
        ContextDataType::Property => match (&result.prop, result.ptr.is_null()) {
            (Some(prop), false) => {
                let type_name = result.ptr.type_name.as_deref().unwrap_or("Unknown");
                if result.index >= 0 {
                    format!("<Property({type_name}.{prop}[{}])>", result.index)
                } else {
                    format!("<Property({type_name}.{prop})>")
                }
            }
            _ => "<Property(None)>".to_string(),
        },
        ContextDataType::Int64 => match result.int_value {
            Some(v) => v.to_string(),
            None => "None".to_string(),
        },
    }
}

pub fn ctx_data_equals(member: &str, s: &str) -> bool { member == s }
pub fn ctx_data_dir(member: &str) -> bool { member.is_empty() }

/* ---------------- WM / data entity reductions ---------------- */

pub type ContextCallback =
    Rc<dyn Fn(&BContext, &str, &mut BContextDataResult) -> ContextResult>;

#[derive(Clone, Debug, Default)]
pub struct WmWindowManager {
    pub handle: u64,
    pub is_interface_locked: bool,
    pub message_bus: Option<u64>,
    pub reports: u64,
}
#[derive(Clone, Debug, Default)]
pub struct WorkSpace {
    pub handle: u64,
    pub sequencer_scene: Option<Scene>,
}
// `ContextCallback` (`Rc<dyn Fn..>`) is not `Debug`, so the three
// structs holding one implement `Debug` manually, reporting only
// whether a callback is installed.
#[derive(Clone, Default)]
pub struct BScreen {
    pub handle: u64,
    pub context: Option<ContextCallback>,
}
impl std::fmt::Debug for BScreen {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BScreen")
            .field("handle", &self.handle)
            .field("context", &self.context.as_ref().map(|_| "<callback>"))
            .finish()
    }
}
#[derive(Clone, Debug)]
pub struct SpaceLink {
    pub space_type: SpaceType,
    pub data: u64,
}
#[derive(Clone)]
pub struct ScrArea {
    pub handle: u64,
    pub space_type: SpaceType,
    pub spacedata: Vec<SpaceLink>,
    pub context: Option<ContextCallback>,
}
impl std::fmt::Debug for ScrArea {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ScrArea")
            .field("handle", &self.handle)
            .field("space_type", &self.space_type)
            .field("spacedata", &self.spacedata)
            .field("context", &self.context.as_ref().map(|_| "<callback>"))
            .finish()
    }
}
#[derive(Clone)]
pub struct ARegion {
    pub handle: u64,
    pub region_type: i32,
    pub regiondata: u64,
    pub context: Option<ContextCallback>,
}
impl std::fmt::Debug for ARegion {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ARegion")
            .field("handle", &self.handle)
            .field("region_type", &self.region_type)
            .field("regiondata", &self.regiondata)
            .field("context", &self.context.as_ref().map(|_| "<callback>"))
            .finish()
    }
}
#[derive(Clone, Debug, Default)]
pub struct WmWindow {
    pub handle: u64,
    pub scene: Option<Scene>,
    pub workspace: Option<WorkSpace>,
    pub screen: Option<BScreen>,
    pub view_layer_name: String,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LayerCollection {
    pub handle: u64,
    pub collection: u64,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Base {
    pub handle: u64,
    pub object: u64,
}
#[derive(Clone, Debug, Default)]
pub struct ViewLayer {
    pub name: String,
    pub handle: u64,
    /// Collection ids present in this view layer.
    pub collections: Vec<u64>,
    pub active_layer_collection: Option<LayerCollection>,
    pub bases: Vec<Base>,
}
#[derive(Clone, Debug, Default)]
pub struct Scene {
    pub id: u64,
    pub master_collection: u64,
    pub toolsettings: Option<u64>,
    pub dynamic_override: Option<u64>,
    pub engine: String,
    pub view_layers: Vec<ViewLayer>,
    pub depsgraph: Option<u64>,
    pub depsgraph_fully_evaluated: bool,
}
impl Scene {
    pub fn view_layer_find(&self, name: &str) -> Option<&ViewLayer> {
        self.view_layers.iter().find(|v| v.name == name)
    }
    pub fn view_layer_default(&self) -> Option<&ViewLayer> { self.view_layers.first() }
}
#[derive(Clone, Copy, Debug, Default)]
pub struct ObjectInfo {
    pub ob_type: i16,
    pub mode: i32,
}

/// Dynamic operator poll message (`bContextPollMsgDyn_Params`).
#[derive(Clone, Default)]
pub struct PollMsgDynParams {
    pub get_fn: Option<fn(u64) -> Option<String>>,
    pub free_fn: Option<fn(u64)>,
    pub user_data: u64,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct BContextPyState {
    pub py_context: u64,
    pub py_context_orig: u64,
}

/* ---------------- bContext ---------------- */

#[derive(Clone, Default)]
pub struct BContext {
    pub thread: i32,
    // wm
    pub manager: Option<WmWindowManager>,
    pub window: Option<WmWindow>,
    pub workspace: Option<WorkSpace>,
    pub screen: Option<BScreen>,
    pub area: Option<ScrArea>,
    pub region: Option<ARegion>,
    pub region_popup: Option<ARegion>,
    pub gizmo_group: Option<u64>,
    pub store: Option<Rc<BContextStore>>,
    pub operator_poll_msg: Option<String>,
    pub operator_poll_msg_dyn_params: PollMsgDynParams,
    // data
    pub main: Option<u64>,
    pub scene: Option<Scene>,
    pub recursion: Cell<i32>,
    pub ui_data_access_deny: bool,
    pub py_init: bool,
    pub py_context: u64,
    pub py_context_orig: u64,
    /// Python context dict members (temp_override), reduced to a map.
    pub py_members: HashMap<String, PointerRna>,
    pub log_flag: CtxLogFlag,
    pub rna_disallow_writes: Option<Rc<Cell<bool>>>,
    /// Stand-in for `BLI_thread_is_main()`.
    pub is_main_thread: bool,
    /// Object type/mode registry for mode derivation by handle.
    pub objects: HashMap<u64, ObjectInfo>,
    /// Collected member-access log lines (CLG stand-in).
    pub member_log: Vec<String>,
    next_depsgraph: u64,
}

impl BContext {
    /// `CTX_create`.
    pub fn create() -> Self {
        Self { is_main_thread: true, next_depsgraph: 1, ..Default::default() }
    }
    /// `CTX_copy` (dynamic poll params are reset, not shallow-copied).
    pub fn copy(&self) -> Self {
        let mut c = self.clone();
        c.operator_poll_msg_dyn_params = PollMsgDynParams::default();
        c
    }
    /// `CTX_free`: clears the poll message (running its free callback).
    pub fn free(&mut self) { self.wm_operator_poll_msg_clear(); }

    /* store */
    pub fn store_get(&self) -> Option<&BContextStore> { self.store.as_deref() }
    pub fn store_set(&mut self, store: Option<Rc<BContextStore>>) { self.store = store; }

    /* python state */
    pub fn py_init_get(&self) -> bool { self.py_init }
    pub fn py_init_set(&mut self, value: bool) { self.py_init = value; }
    pub fn py_dict_get(&self) -> u64 { self.py_context }
    pub fn py_dict_get_orig(&self) -> u64 { self.py_context_orig }
    pub fn py_state_push(&mut self, state: &mut BContextPyState, value: u64) {
        state.py_context = self.py_context;
        state.py_context_orig = self.py_context_orig;
        self.py_context = value;
        self.py_context_orig = value;
    }
    pub fn py_state_pop(&mut self, state: &BContextPyState) {
        self.py_context = state.py_context;
        self.py_context_orig = state.py_context_orig;
    }
    pub fn rna_disallow_write_set_p(&mut self, flag: Option<Rc<Cell<bool>>>) {
        self.rna_disallow_writes = flag;
    }
    pub fn member_rna_write_check(&self) -> bool {
        match &self.rna_disallow_writes {
            Some(f) => !f.get(),
            None => true,
        }
    }
    pub fn member_logging_flag_set(&mut self, flag: CtxLogFlag) { self.log_flag = flag; }
    pub fn member_logging_flag_get(&self) -> CtxLogFlag { self.log_flag }
    pub fn member_logging_get(&self) -> bool { self.log_flag.contains(CtxLogFlag::ACCESS) }

    fn log_access(&mut self, member: &str, result: &BContextDataResult, lookup: ContextResult) {
        if !self.member_logging_get() {
            return;
        }
        if self.log_flag.contains(CtxLogFlag::HIDE_MISSING)
            && lookup == ContextResult::MemberNotFound
        {
            return;
        }
        self.member_log.push(format!("unknown:0: {member}={}", ctx_result_brief_repr(result)));
    }

    /// `ctx_wm_python_context_get`: Python override wins over the stored
    /// WM pointer; non-main thread yields nothing.
    fn wm_python_context_get(
        &mut self, member: &str, member_type: &str, fall_through: u64,
    ) -> u64 {
        let mut found = false;
        let mut return_data = 0;
        if self.py_context != 0 {
            if let Some(ptr) = self.py_members.get(member).cloned() {
                found = true;
                if !ptr.is_null()
                    && ptr.type_name.as_deref().map(|t| rna_struct_is_a(t, member_type))
                        == Some(true)
                {
                    return_data = ptr.data;
                }
                let result = BContextDataResult { ptr, ..Default::default() };
                self.log_access(member, &result, ContextResult::Ok);
            }
        }
        if !found {
            let result = BContextDataResult {
                ptr: PointerRna::new(None, member_type, fall_through),
                ..Default::default()
            };
            return_data = fall_through;
            self.log_access(member, &result, ContextResult::MemberNotFound);
        }
        if !self.is_main_thread {
            return 0;
        }
        return_data
    }

    /// `ctx_data_get`: the member lookup chain.
    pub fn data_get_internal(
        &mut self, member: &str, result: &mut BContextDataResult,
    ) -> ContextResult {
        *result = BContextDataResult::default();
        // Python context dict first.
        if self.py_context != 0 {
            if let Some(ptr) = self.py_members.get(member).cloned() {
                result.ptr = ptr;
                let snapshot = result.clone();
                self.log_access(member, &snapshot, ContextResult::Ok);
                return ContextResult::Ok;
            }
        }
        if !self.is_main_thread || self.ui_data_access_deny {
            return ContextResult::MemberNotFound;
        }
        let recursion = self.recursion.get();
        let mut done = 0i32;
        // Priority merge: 1 (ok) > -1 (no data) > 0 (not found).
        let merge = |done: i32, ret: i32| -> i32 {
            if ret == 0 { done } else { -((-ret) | (-done)) }
        };
        if done != 1 && recursion < 1 {
            if let Some(store) = self.store.clone() {
                self.recursion.set(1);
                if let Some(ptr) = ctx_store_ptr_lookup(&store, member, None) {
                    result.ptr = ptr.clone();
                    done = 1;
                } else if let Some(s) = ctx_store_string_lookup(&store, member) {
                    result.str_value = s.to_string();
                    result.result_type = ContextDataType::String;
                    done = 1;
                } else if let Some(v) = ctx_store_int_lookup(&store, member) {
                    result.int_value = Some(v);
                    result.result_type = ContextDataType::Int64;
                    done = 1;
                }
            }
        }
        if done != 1 && recursion < 2 {
            if let Some(cb) = self.region.as_ref().and_then(|r| r.context.clone()) {
                self.recursion.set(2);
                let ret = cb(self, member, result) as i32;
                done = merge(done, ret);
            }
        }
        if done != 1 && recursion < 3 {
            if let Some(cb) = self.area.as_ref().and_then(|a| a.context.clone()) {
                self.recursion.set(3);
                let ret = cb(self, member, result) as i32;
                done = merge(done, ret);
            }
        }
        if done != 1 && recursion < 4 {
            if let Some(cb) = self.screen.as_ref().and_then(|s| s.context.clone()) {
                self.recursion.set(4);
                let ret = cb(self, member, result) as i32;
                done = merge(done, ret);
            }
        }
        self.recursion.set(recursion);
        let final_result = ContextResult::from_i32(done);
        if matches!(final_result, ContextResult::Ok | ContextResult::NoData) {
            let snapshot = result.clone();
            self.log_access(member, &snapshot, final_result);
        }
        final_result
    }

    fn data_pointer_get_raw(&mut self, member: &str) -> u64 {
        let mut result = BContextDataResult::default();
        if self.data_get_internal(member, &mut result) == ContextResult::Ok {
            debug_assert_eq!(result.result_type, ContextDataType::Pointer);
            return result.ptr.data;
        }
        0
    }
    fn data_pointer_verify(&mut self, member: &str) -> Option<u64> {
        let mut result = BContextDataResult::default();
        if self.data_get_internal(member, &mut result) == ContextResult::Ok {
            return Some(result.ptr.data);
        }
        None
    }
    fn data_collection_get_internal(&mut self, member: &str) -> Option<Vec<PointerRna>> {
        let mut result = BContextDataResult::default();
        if self.data_get_internal(member, &mut result) == ContextResult::Ok {
            debug_assert_eq!(result.result_type, ContextDataType::Collection);
            return Some(result.list);
        }
        None
    }
    /// `ctx_data_base_collection_get`: map object pointers to view-layer bases.
    fn data_base_collection_get(&mut self, member: &str) -> Option<Vec<PointerRna>> {
        let objects = self.data_collection_get_internal(member)?;
        if objects.is_empty() {
            return None;
        }
        let scene_id = self.scene.as_ref().map(|s| s.id).unwrap_or(0);
        let view_layer = self.data_view_layer().cloned();
        let mut result = BContextDataResult::default();
        let mut ok = false;
        if let Some(vl) = view_layer {
            for ptr in &objects {
                if let Some(base) = vl.bases.iter().find(|b| b.object == ptr.data) {
                    result.data_list_add(Some(scene_id), "ObjectBase", base.handle);
                    ok = true;
                }
            }
        }
        result.data_type_set(ContextDataType::Collection);
        if ok { Some(result.list) } else { None }
    }

    /* public data getters */
    pub fn data_pointer_get(&mut self, member: &str) -> PointerRna {
        let mut result = BContextDataResult::default();
        if self.data_get_internal(member, &mut result) == ContextResult::Ok {
            return result.ptr;
        }
        PointerRna::default()
    }
    pub fn data_pointer_get_type(&mut self, member: &str, type_name: &str) -> PointerRna {
        self.data_pointer_get_type_impl(member, type_name)
    }
    pub fn data_pointer_get_type_silent(
        &mut self, member: &str, type_name: &str,
    ) -> PointerRna {
        self.data_pointer_get_type_impl(member, type_name)
    }
    fn data_pointer_get_type_impl(&mut self, member: &str, type_name: &str) -> PointerRna {
        let ptr = self.data_pointer_get(member);
        if !ptr.is_null()
            && ptr.type_name.as_deref().map(|t| rna_struct_is_a(t, type_name)) == Some(true)
        {
            return ptr;
        }
        PointerRna::default()
    }
    pub fn data_collection_get(&mut self, member: &str) -> Vec<PointerRna> {
        self.data_collection_get_internal(member).unwrap_or_default()
    }
    /// `CTX_data_collection_remap_property`: `propname` values are supplied
    /// by the caller map (RNA property read reduction).
    pub fn data_collection_remap_property(
        collection: &mut [PointerRna], remap: &dyn Fn(&PointerRna) -> PointerRna,
    ) {
        for ptr in collection.iter_mut() {
            *ptr = remap(ptr);
        }
    }
    pub fn data_string_get(&mut self, member: &str) -> Option<String> {
        let mut result = BContextDataResult::default();
        if self.data_get_internal(member, &mut result) == ContextResult::Ok {
            return Some(result.str_value);
        }
        None
    }
    pub fn data_int_get(&mut self, member: &str) -> Option<i64> {
        let mut result = BContextDataResult::default();
        if self.data_get_internal(member, &mut result) == ContextResult::Ok {
            return result.int_value;
        }
        None
    }
    /// `CTX_data_get` full form.
    pub fn data_get(&mut self, member: &str) -> (ContextResult, BContextDataResult) {
        let mut result = BContextDataResult::default();
        let ret = self.data_get_internal(member, &mut result);
        if ret != ContextResult::Ok {
            result = BContextDataResult::default();
        }
        (ret, result)
    }
    /// `CTX_data_dir_get_ex` (`rna_members` = RNA Context property names).
    pub fn data_dir_get_ex(
        &mut self, use_store: bool, rna_members: Option<&[String]>, use_all: bool,
    ) -> Vec<String> {
        let mut lb: Vec<String> = Vec::new();
        let mut add = |lb: &mut Vec<String>, member: &str| {
            if !use_all && member == "scene" {
                return;
            }
            if !lb.iter().any(|m| m == member) {
                lb.push(member.to_string());
            }
        };
        if let Some(members) = rna_members {
            for m in members {
                add(&mut lb, m);
            }
        }
        if use_store {
            if let Some(store) = &self.store {
                for entry in &store.entries {
                    add(&mut lb, &entry.name.clone());
                }
            }
        }
        for cb in [
            self.region.as_ref().and_then(|r| r.context.clone()),
            self.area.as_ref().and_then(|a| a.context.clone()),
            self.screen.as_ref().and_then(|s| s.context.clone()),
        ]
        .into_iter()
        .flatten()
        {
            let mut result = BContextDataResult::default();
            cb(self, "", &mut result);
            for m in result.dir.clone() {
                add(&mut lb, &m);
            }
        }
        lb
    }
    pub fn data_dir_get(&mut self) -> Vec<String> {
        self.data_dir_get_ex(true, None, false)
    }
    pub fn data_list_count(
        &mut self, func: &dyn Fn(&mut BContext) -> Option<Vec<PointerRna>>,
    ) -> usize {
        func(self).map(|l| l.len()).unwrap_or(0)
    }

    /* wm getters */
    pub fn wm_manager(&self) -> Option<&WmWindowManager> { self.manager.as_ref() }
    pub fn wm_interface_locked(&self) -> bool {
        self.manager.as_ref().map(|m| m.is_interface_locked).unwrap_or(false)
    }
    pub fn wm_window(&mut self) -> u64 {
        let fall = self.window.as_ref().map(|w| w.handle).unwrap_or(0);
        self.wm_python_context_get("window", "Window", fall)
    }
    pub fn wm_workspace(&mut self) -> u64 {
        let fall = self.workspace.as_ref().map(|w| w.handle).unwrap_or(0);
        self.wm_python_context_get("workspace", "WorkSpace", fall)
    }
    pub fn wm_screen(&mut self) -> u64 {
        let fall = self.screen.as_ref().map(|s| s.handle).unwrap_or(0);
        self.wm_python_context_get("screen", "Screen", fall)
    }
    pub fn wm_area(&mut self) -> u64 {
        let fall = self.area.as_ref().map(|a| a.handle).unwrap_or(0);
        self.wm_python_context_get("area", "Area", fall)
    }
    pub fn wm_space_data(&self) -> Option<&SpaceLink> {
        self.area.as_ref().and_then(|a| a.spacedata.first())
    }
    pub fn wm_region(&mut self) -> u64 {
        let fall = self.region.as_ref().map(|r| r.handle).unwrap_or(0);
        self.wm_python_context_get("region", "Region", fall)
    }
    pub fn wm_region_data(&self) -> u64 {
        self.region.as_ref().map(|r| r.regiondata).unwrap_or(0)
    }
    pub fn wm_region_popup(&self) -> Option<&ARegion> { self.region_popup.as_ref() }
    pub fn wm_gizmo_group(&self) -> Option<u64> { self.gizmo_group }
    pub fn wm_message_bus(&self) -> Option<u64> {
        self.manager.as_ref().and_then(|m| m.message_bus)
    }
    pub fn wm_reports(&self) -> Option<u64> { self.manager.as_ref().map(|m| m.reports) }
    fn wm_space_of_type(&self, t: SpaceType) -> Option<u64> {
        let area = self.area.as_ref()?;
        if area.space_type == t {
            area.spacedata.first().map(|s| s.data)
        } else {
            None
        }
    }
    pub fn wm_view3d(&self) -> Option<u64> { self.wm_space_of_type(SpaceType::View3d) }
    pub fn wm_region_view3d(&self) -> Option<u64> {
        let area = self.area.as_ref()?;
        let region = self.region.as_ref()?;
        if area.space_type == SpaceType::View3d && region.region_type == RGN_TYPE_WINDOW {
            Some(region.regiondata)
        } else {
            None
        }
    }
    pub fn wm_space_text(&self) -> Option<u64> { self.wm_space_of_type(SpaceType::Text) }
    pub fn wm_space_console(&self) -> Option<u64> { self.wm_space_of_type(SpaceType::Console) }
    pub fn wm_space_image(&self) -> Option<u64> { self.wm_space_of_type(SpaceType::Image) }
    pub fn wm_space_properties(&self) -> Option<u64> {
        self.wm_space_of_type(SpaceType::Properties)
    }
    pub fn wm_space_file(&self) -> Option<u64> { self.wm_space_of_type(SpaceType::File) }
    pub fn wm_space_seq(&self) -> Option<u64> { self.wm_space_of_type(SpaceType::Seq) }
    pub fn wm_space_outliner(&self) -> Option<u64> {
        self.wm_space_of_type(SpaceType::Outliner)
    }
    pub fn wm_space_nla(&self) -> Option<u64> { self.wm_space_of_type(SpaceType::Nla) }
    pub fn wm_space_node(&self) -> Option<u64> { self.wm_space_of_type(SpaceType::Node) }
    pub fn wm_space_graph(&self) -> Option<u64> { self.wm_space_of_type(SpaceType::Graph) }
    pub fn wm_space_action(&self) -> Option<u64> { self.wm_space_of_type(SpaceType::Action) }
    pub fn wm_space_info(&self) -> Option<u64> { self.wm_space_of_type(SpaceType::Info) }
    pub fn wm_space_userpref(&self) -> Option<u64> {
        self.wm_space_of_type(SpaceType::UserPref)
    }
    pub fn wm_space_clip(&self) -> Option<u64> { self.wm_space_of_type(SpaceType::Clip) }
    pub fn wm_space_topbar(&self) -> Option<u64> { self.wm_space_of_type(SpaceType::TopBar) }
    pub fn wm_space_spreadsheet(&self) -> Option<u64> {
        self.wm_space_of_type(SpaceType::Spreadsheet)
    }
    pub fn wm_space_project(&self) -> Option<u64> { self.wm_space_of_type(SpaceType::Project) }

    /* wm setters (with Python member clearing) */
    fn py_clear_members(&mut self, members: &[&str]) {
        if self.py_context != 0 {
            for m in members {
                self.py_members.remove(*m);
            }
        }
    }
    pub fn wm_manager_set(&mut self, wm: Option<WmWindowManager>) {
        self.manager = wm;
        self.window = None;
        self.screen = None;
        self.area = None;
        self.region = None;
    }
    pub fn wm_window_set(&mut self, win: Option<WmWindow>) {
        if let Some(w) = &win {
            if w.scene.is_some() {
                self.scene = w.scene.clone();
            }
            self.workspace = w.workspace.clone();
            self.screen = w.screen.clone();
        } else {
            self.workspace = None;
            self.screen = None;
        }
        self.window = win;
        self.area = None;
        self.region = None;
        self.py_clear_members(&["window", "scene", "workspace", "screen", "area",
                                "space_data", "region", "region_data"]);
    }
    pub fn wm_screen_set(&mut self, screen: Option<BScreen>) {
        self.screen = screen;
        self.area = None;
        self.region = None;
        self.py_clear_members(&["screen", "area", "space_data", "region", "region_data"]);
    }
    pub fn wm_area_set(&mut self, area: Option<ScrArea>) {
        self.area = area;
        self.region = None;
        self.py_clear_members(&["area", "space_data", "region", "region_data"]);
    }
    pub fn wm_region_set(&mut self, region: Option<ARegion>) {
        self.region = region;
        self.py_clear_members(&["region", "region_data"]);
    }
    pub fn wm_region_popup_set(&mut self, region_popup: Option<ARegion>) {
        debug_assert!(region_popup
            .as_ref()
            .map(|r| r.region_type == RGN_TYPE_TEMPORARY)
            .unwrap_or(true));
        self.region_popup = region_popup;
    }
    pub fn wm_gizmo_group_set(&mut self, gzgroup: Option<u64>) {
        self.gizmo_group = gzgroup;
    }
    pub fn wm_operator_poll_msg_clear(&mut self) {
        if let Some(free) = self.operator_poll_msg_dyn_params.free_fn {
            free(self.operator_poll_msg_dyn_params.user_data);
        }
        self.operator_poll_msg_dyn_params = PollMsgDynParams::default();
        self.operator_poll_msg = None;
    }
    pub fn wm_operator_poll_msg_set(&mut self, msg: Option<&str>) {
        self.wm_operator_poll_msg_clear();
        self.operator_poll_msg = msg.map(|s| s.to_string());
    }
    pub fn wm_operator_poll_msg_set_dynamic(&mut self, params: PollMsgDynParams) {
        self.wm_operator_poll_msg_clear();
        self.operator_poll_msg_dyn_params = params;
    }
    /// Returns (message, must_free) like upstream `r_free`.
    pub fn wm_operator_poll_msg_get(&self) -> (Option<String>, bool) {
        if let Some(get) = self.operator_poll_msg_dyn_params.get_fn {
            let msg = get(self.operator_poll_msg_dyn_params.user_data);
            let must_free = msg.is_some();
            return (msg, must_free);
        }
        (self.operator_poll_msg.clone(), false)
    }

    /* data accessors */
    pub fn data_main(&mut self) -> Option<u64> {
        if let Some(id) = self.data_pointer_verify("blend_data") {
            return Some(id);
        }
        self.main
    }
    pub fn data_main_set(&mut self, bmain: Option<u64>) { self.main = bmain; }
    pub fn data_scene(&mut self) -> Option<&Scene> {
        // Override by handle: resolve against the stored scene when it
        // matches; a foreign scene override is tracked by id only.
        if let Some(id) = self.data_pointer_verify("scene") {
            if self.scene.as_ref().map(|s| s.id) != Some(id) {
                self.scene = Some(Scene { id, ..Default::default() });
            }
        }
        self.scene.as_ref()
    }
    pub fn data_sequencer_scene(&mut self) -> Option<Scene> {
        if let Some(id) = self.data_pointer_verify("sequencer_scene") {
            return Some(Scene { id, ..Default::default() });
        }
        self.workspace.as_ref().and_then(|w| w.sequencer_scene.clone())
    }
    pub fn data_dynamic_override(&mut self) -> Option<u64> {
        if let Some(id) = self.data_pointer_verify("dynamic_override") {
            return Some(id);
        }
        self.scene.as_ref().and_then(|s| s.dynamic_override)
    }
    pub fn data_view_layer(&mut self) -> Option<&ViewLayer> {
        if let Some(handle) = self.data_pointer_verify("view_layer") {
            let idx = self.scene.as_ref().and_then(|s| {
                s.view_layers.iter().position(|v| v.handle == handle)
            });
            if let Some(i) = idx {
                return self.scene.as_ref().map(|s| &s.view_layers[i]);
            }
        }
        let win_layer = self.window.as_ref().map(|w| w.view_layer_name.clone());
        let scene = self.scene.as_ref()?;
        if let Some(name) = win_layer {
            if let Some(vl) = scene.view_layer_find(&name) {
                return Some(vl);
            }
        }
        scene.view_layer_default()
    }
    pub fn data_engine_type(&mut self) -> Option<String> {
        self.data_scene().map(|s| s.engine.clone())
    }
    pub fn data_layer_collection(&mut self) -> Option<LayerCollection> {
        let vl = self.data_view_layer().cloned();
        if let Some(handle) = self.data_pointer_verify("layer_collection") {
            if let Some(vl) = &vl {
                if let Some(lc) = &vl.active_layer_collection {
                    if lc.handle == handle && vl.collections.contains(&lc.collection) {
                        return Some(lc.clone());
                    }
                }
            }
        }
        vl.and_then(|v| v.active_layer_collection)
    }
    pub fn data_collection(&mut self) -> Option<u64> {
        if let Some(id) = self.data_pointer_verify("collection") {
            return Some(id);
        }
        if let Some(lc) = self.data_layer_collection() {
            return Some(lc.collection);
        }
        self.scene.as_ref().map(|s| s.master_collection)
    }
    pub fn data_mode_enum(&mut self) -> ContextObjectMode {
        let edit = self.data_edit_object();
        let (obedit, ob, mode) = if edit != 0 {
            (self.objects.get(&edit).copied(), None, ob_mode::OBJECT)
        } else {
            let active = self.data_active_object();
            let info = if active != 0 { self.objects.get(&active).copied() } else { None };
            (None, info, info.map(|i| i.mode).unwrap_or(ob_mode::OBJECT))
        };
        ctx_data_mode_enum_ex(obedit, ob, mode)
    }
    pub fn data_mode_string(&mut self) -> &'static str {
        ctx_mode_string(self.data_mode_enum())
    }
    pub fn data_scene_set(&mut self, scene: Option<Scene>) {
        self.scene = scene;
        self.py_clear_members(&["scene"]);
    }
    pub fn data_ui_context_access_deny(&mut self, deny: bool) {
        self.ui_data_access_deny = deny;
    }
    pub fn data_tool_settings(&mut self) -> Option<u64> {
        if let Some(id) = self.data_pointer_verify("tool_settings") {
            return Some(id);
        }
        self.scene.as_ref().and_then(|s| s.toolsettings)
    }

    /* collection accessors */
    pub fn data_selected_ids(&mut self) -> Option<Vec<PointerRna>> {
        self.data_collection_get_internal("selected_ids")
    }
    pub fn data_selected_nodes(&mut self) -> Option<Vec<PointerRna>> {
        self.data_collection_get_internal("selected_nodes")
    }
    pub fn data_selected_editable_objects(&mut self) -> Option<Vec<PointerRna>> {
        self.data_collection_get_internal("selected_editable_objects")
    }
    pub fn data_selected_editable_bases(&mut self) -> Option<Vec<PointerRna>> {
        self.data_base_collection_get("selected_editable_objects")
    }
    pub fn data_editable_objects(&mut self) -> Option<Vec<PointerRna>> {
        self.data_collection_get_internal("editable_objects")
    }
    pub fn data_editable_bases(&mut self) -> Option<Vec<PointerRna>> {
        self.data_base_collection_get("editable_objects")
    }
    pub fn data_selected_objects(&mut self) -> Option<Vec<PointerRna>> {
        self.data_collection_get_internal("selected_objects")
    }
    pub fn data_selected_bases(&mut self) -> Option<Vec<PointerRna>> {
        self.data_base_collection_get("selected_objects")
    }
    pub fn data_visible_objects(&mut self) -> Option<Vec<PointerRna>> {
        self.data_collection_get_internal("visible_objects")
    }
    pub fn data_visible_bases(&mut self) -> Option<Vec<PointerRna>> {
        self.data_base_collection_get("visible_objects")
    }
    pub fn data_selectable_objects(&mut self) -> Option<Vec<PointerRna>> {
        self.data_collection_get_internal("selectable_objects")
    }
    pub fn data_selectable_bases(&mut self) -> Option<Vec<PointerRna>> {
        self.data_base_collection_get("selectable_objects")
    }
    pub fn data_selected_bones(&mut self) -> Option<Vec<PointerRna>> {
        self.data_collection_get_internal("selected_bones")
    }
    pub fn data_selected_editable_bones(&mut self) -> Option<Vec<PointerRna>> {
        self.data_collection_get_internal("selected_editable_bones")
    }
    pub fn data_visible_bones(&mut self) -> Option<Vec<PointerRna>> {
        self.data_collection_get_internal("visible_bones")
    }
    pub fn data_editable_bones(&mut self) -> Option<Vec<PointerRna>> {
        self.data_collection_get_internal("editable_bones")
    }
    pub fn data_selected_pose_bones(&mut self) -> Option<Vec<PointerRna>> {
        self.data_collection_get_internal("selected_pose_bones")
    }
    pub fn data_selected_pose_bones_from_active_object(
        &mut self,
    ) -> Option<Vec<PointerRna>> {
        self.data_collection_get_internal("selected_pose_bones_from_active_object")
    }
    pub fn data_visible_pose_bones(&mut self) -> Option<Vec<PointerRna>> {
        self.data_collection_get_internal("visible_pose_bones")
    }

    /* single-object accessors */
    pub fn data_active_object(&mut self) -> u64 {
        self.data_pointer_get_raw("active_object")
    }
    pub fn data_active_base(&mut self) -> Option<Base> {
        let ob = self.data_active_object();
        if ob == 0 {
            return None;
        }
        let vl = self.data_view_layer().cloned()?;
        vl.bases.iter().find(|b| b.object == ob).cloned()
    }
    pub fn data_edit_object(&mut self) -> u64 { self.data_pointer_get_raw("edit_object") }
    pub fn data_edit_image(&mut self) -> u64 { self.data_pointer_get_raw("edit_image") }
    pub fn data_edit_text(&mut self) -> u64 { self.data_pointer_get_raw("edit_text") }
    pub fn data_edit_movieclip(&mut self) -> u64 {
        self.data_pointer_get_raw("edit_movieclip")
    }
    pub fn data_edit_mask(&mut self) -> u64 { self.data_pointer_get_raw("edit_mask") }
    pub fn data_active_bone(&mut self) -> u64 { self.data_pointer_get_raw("active_bone") }
    pub fn data_edit_cachefile(&mut self) -> u64 {
        self.data_pointer_get_raw("edit_cachefile")
    }
    pub fn data_active_pose_bone(&mut self) -> u64 {
        self.data_pointer_get_raw("active_pose_bone")
    }
    pub fn data_active_pose_bone_ptr(&mut self) -> PointerRna {
        self.data_pointer_get("active_pose_bone")
    }
    pub fn wm_asset_library_ref(&mut self) -> u64 {
        self.data_pointer_get_raw("asset_library_reference")
    }
    pub fn wm_asset(&mut self) -> u64 { self.data_pointer_get_raw("asset") }

    /* depsgraph */
    pub fn data_depsgraph_pointer(&mut self) -> Option<u64> {
        let scene = self.scene.as_mut()?;
        if scene.depsgraph.is_none() {
            scene.depsgraph = Some(self.next_depsgraph);
            self.next_depsgraph += 1;
        }
        scene.depsgraph
    }
    pub fn data_expect_evaluated_depsgraph(&mut self) -> Option<u64> {
        self.data_depsgraph_pointer()
    }
    pub fn data_ensure_evaluated_depsgraph(
        &mut self, rna_write_check: bool,
    ) -> Option<u64> {
        let dg = self.data_depsgraph_pointer()?;
        if rna_write_check && !self.member_rna_write_check() {
            return Some(dg);
        }
        if let Some(scene) = self.scene.as_mut() {
            scene.depsgraph_fully_evaluated = true;
        }
        Some(dg)
    }
    pub fn data_depsgraph_on_load(&self) -> Option<u64> {
        self.scene.as_ref().and_then(|s| s.depsgraph)
    }
}

/// `CTX_data_mode_enum_ex`.
pub fn ctx_data_mode_enum_ex(
    obedit: Option<ObjectInfo>, ob: Option<ObjectInfo>, object_mode: i32,
) -> ContextObjectMode {
    use ContextObjectMode as M;
    if let Some(edit) = obedit {
        return match edit.ob_type {
            ob_type::MESH => M::EditMesh,
            ob_type::CURVES_LEGACY => M::EditCurve,
            ob_type::SURF => M::EditSurface,
            ob_type::FONT => M::EditText,
            ob_type::ARMATURE => M::EditArmature,
            ob_type::MBALL => M::EditMetaball,
            ob_type::LATTICE => M::EditLattice,
            ob_type::CURVES => M::EditCurves,
            ob_type::GREASE_PENCIL => M::EditGreasePencil,
            ob_type::POINTCLOUD => M::EditPointcloud,
            _ => M::Object,
        };
    }
    if let Some(ob) = ob {
        if object_mode & ob_mode::POSE != 0 { return M::Pose; }
        if object_mode & ob_mode::SCULPT != 0 { return M::Sculpt; }
        if object_mode & ob_mode::WEIGHT_PAINT != 0 { return M::PaintWeight; }
        if object_mode & ob_mode::VERTEX_PAINT != 0 { return M::PaintVertex; }
        if object_mode & ob_mode::TEXTURE_PAINT != 0 { return M::PaintTexture; }
        if object_mode & ob_mode::PARTICLE_EDIT != 0 { return M::Particle; }
        if object_mode & ob_mode::PAINT_GREASE_PENCIL != 0
            && ob.ob_type == ob_type::GREASE_PENCIL
        {
            return M::PaintGreasePencil;
        }
        if object_mode & ob_mode::EDIT_GPENCIL_LEGACY != 0 {
            return M::EditGpencilLegacy;
        }
        if object_mode & ob_mode::SCULPT_GREASE_PENCIL != 0
            && ob.ob_type == ob_type::GREASE_PENCIL
        {
            return M::SculptGreasePencil;
        }
        if object_mode & ob_mode::WEIGHT_GREASE_PENCIL != 0
            && ob.ob_type == ob_type::GREASE_PENCIL
        {
            return M::WeightGreasePencil;
        }
        if object_mode & ob_mode::VERTEX_GREASE_PENCIL != 0
            && ob.ob_type == ob_type::GREASE_PENCIL
        {
            return M::VertexGreasePencil;
        }
        if object_mode & ob_mode::SCULPT_CURVES != 0 { return M::SculptCurves; }
    }
    M::Object
}

#[cfg(test)]
mod tests {
    use super::*;
    fn store_with(entries: Vec<BContextStoreEntry>) -> Rc<BContextStore> {
        Rc::new(BContextStore { entries, used: true })
    }
    #[test]
    fn store_shadowing_and_extend() {
        let mut contexts: Vec<BContextStore> = Vec::new();
        ctx_store_add_int(&mut contexts, "frame", 1);
        ctx_store_add_int(&mut contexts, "frame", 2);
        assert_eq!(contexts.len(), 1);
        assert_eq!(ctx_store_int_lookup(&contexts[0], "frame"), Some(2));
        contexts[0].used = true;
        ctx_store_add_string(&mut contexts, "mode", "OBJECT");
        assert_eq!(contexts.len(), 2);
        assert_eq!(ctx_store_int_lookup(&contexts[1], "frame"), Some(2));
        assert_eq!(ctx_store_string_lookup(&contexts[1], "mode"), Some("OBJECT"));
    }
    #[test]
    fn lookup_chain_store_then_callbacks() {
        let mut ctx = BContext::create();
        ctx.store_set(Some(store_with(vec![BContextStoreEntry {
            name: "active_object".into(),
            value: StoreValue::Pointer(PointerRna::id_pointer(42, "Object")),
        }])));
        ctx.area = Some(ScrArea {
            handle: 1,
            space_type: SpaceType::View3d,
            spacedata: vec![],
            context: Some(Rc::new(|_, member, result| {
                if member == "edit_object" {
                    result.data_id_pointer_set(7, "Object");
                    ContextResult::Ok
                } else if member.is_empty() {
                    result.data_dir_set(vec!["edit_object".into(), "scene".into()]);
                    ContextResult::Ok
                } else {
                    ContextResult::MemberNotFound
                }
            })),
        });
        assert_eq!(ctx.data_active_object(), 42);
        assert_eq!(ctx.data_edit_object(), 7);
        assert_eq!(ctx.data_pointer_get_raw("missing"), 0);
        // "scene" excluded from dir unless use_all.
        assert_eq!(ctx.data_dir_get(), vec!["active_object", "edit_object"]);
    }
    #[test]
    fn python_override_and_clearing() {
        let mut ctx = BContext::create();
        ctx.window = Some(WmWindow { handle: 10, ..Default::default() });
        ctx.py_context = 1;
        ctx.py_members.insert(
            "window".into(),
            PointerRna::new(None, "Window", 99),
        );
        assert_eq!(ctx.wm_window(), 99);
        ctx.wm_window_set(Some(WmWindow { handle: 11, ..Default::default() }));
        assert_eq!(ctx.wm_window(), 11, "override cleared by setter");
        ctx.is_main_thread = false;
        assert_eq!(ctx.wm_window(), 0);
    }
    #[test]
    fn mode_enum_and_strings() {
        let edit = ObjectInfo { ob_type: ob_type::MESH, mode: ob_mode::EDIT };
        assert_eq!(
            ctx_data_mode_enum_ex(Some(edit), None, 0),
            ContextObjectMode::EditMesh
        );
        let ob = ObjectInfo { ob_type: ob_type::MESH, mode: ob_mode::POSE };
        assert_eq!(
            ctx_data_mode_enum_ex(None, Some(ob), ob_mode::POSE),
            ContextObjectMode::Pose
        );
        assert_eq!(ctx_mode_string(ContextObjectMode::Pose), "posemode");
        assert_eq!(DATA_MODE_STRINGS.len() as i32, CTX_MODE_NUM);
    }
    #[test]
    fn poll_msg_dynamic() {
        fn get(_: u64) -> Option<String> { Some("dyn".into()) }
        let mut ctx = BContext::create();
        ctx.wm_operator_poll_msg_set(Some("static"));
        assert_eq!(ctx.wm_operator_poll_msg_get(), (Some("static".into()), false));
        ctx.wm_operator_poll_msg_set_dynamic(PollMsgDynParams {
            get_fn: Some(get),
            free_fn: None,
            user_data: 0,
        });
        assert_eq!(ctx.wm_operator_poll_msg_get(), (Some("dyn".into()), true));
        ctx.wm_operator_poll_msg_clear();
        assert_eq!(ctx.wm_operator_poll_msg_get(), (None, false));
    }
    #[test]
    fn brief_repr() {
        let mut r = BContextDataResult::default();
        r.ptr = PointerRna {
            owner_id: Some(1),
            type_name: Some("Object".into()),
            data: 0x1234,
            name: Some("Cube".into()),
        };
        assert_eq!(ctx_result_brief_repr(&r), "<Object(\"Cube\") at 0x1234>");
        r.result_type = ContextDataType::Int64;
        r.int_value = Some(5);
        assert_eq!(ctx_result_brief_repr(&r), "5");
    }
}

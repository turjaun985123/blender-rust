//! Rust port of upstream Blender file `source/blender/bmesh/intern/bmesh_operators.cc`.
//! Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
//! Operator runtime: init/exec/finish with nested tool-flag layers,
//! slot get/set/copy/append, element-buffer filling from header/tool
//! flags (respecting hide), mapping slots, slot iteration, the error
//! stack, and the formatted-string init/call mini-language.
//! Omissions: varargs become a typed argument queue (`BmOpArg`);
//! MemArena/GHash become Vec/HashMap; selection flush/hide propagation
//! into connected geometry (`BM_elem_select_set`/`hide_set`) is reduced
//! to setting the element's own header flag; edit begin/end hooks
//! (multires/normals/select validation) are represented by the
//! `type_flag` recorded on the operator; unknown operator names fail
//! cleanly instead of falling back to opcode 0. Flag-layer alloc/free
//! copies layers exactly as upstream (push past level 0 allocates,
//! pop frees, level 0 clears).
//! Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/intern/bmesh_operators.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 1881;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

use std::collections::{HashMap, VecDeque};

pub const BM_VERT: u8 = 1;
pub const BM_EDGE: u8 = 2;
pub const BM_LOOP: u8 = 4;
pub const BM_FACE: u8 = 8;
pub const BM_ALL_NOLOOP: u8 = BM_VERT | BM_EDGE | BM_FACE;
pub const BM_ELEM_SELECT: u8 = 1 << 0;
pub const BM_ELEM_HIDDEN: u8 = 1 << 1;
pub const BMO_OP_MAX_SLOTS: usize = 21;
pub const BMO_OP_SLOT_TOTAL_TYPES: usize = 11;
pub const BMO_FLAG_RESPECT_HIDE: i32 = 1;
pub const BMO_FLAG_DEFAULTS: i32 = BMO_FLAG_RESPECT_HIDE;

/// Size of one element of each slot type (`BMO_OPSLOT_TYPEINFO`),
/// indexed by slot-type value; 0 = sentinel/unused.
pub const BMO_OPSLOT_TYPEINFO: [usize; BMO_OP_SLOT_TOTAL_TYPES] = [
    0, // sentinel
    4, // bool (int)
    4, // int
    4, // float
    8, // ptr
    8, // mat (pointer)
    0, // unused
    0, // unused
    12, // vec float[3]
    8, // element buf (pointer)
    8, // mapping (pointer)
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum BmElem {
    Vert(usize),
    Edge(usize),
    Face(usize),
}
impl BmElem {
    pub fn htype(self) -> u8 {
        match self {
            Self::Vert(_) => BM_VERT,
            Self::Edge(_) => BM_EDGE,
            Self::Face(_) => BM_FACE,
        }
    }
    pub fn index(self) -> usize {
        match self {
            Self::Vert(i) | Self::Edge(i) | Self::Face(i) => i,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum BmOpSlotType {
    Bool = 1,
    Int = 2,
    Flt = 3,
    Ptr = 4,
    Mat = 5,
    Vec = 8,
    ElementBuf = 9,
    Mapping = 10,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum BmOpSlotSubTypeMap {
    Empty = 64,
    Elem = 65,
    Flt = 66,
    Int = 67,
    Bool = 68,
    Internal = 69,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum BmOpSlotSubTypePtr {
    BMesh = 100,
    Scene = 101,
    Object = 102,
    Mesh = 103,
    Struct = 104,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum BmOpSlotSubTypeInt {
    Enum = 200,
    Flag = 201,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BmOpSlotSubType {
    None,
    Elem(i32),
    Map(BmOpSlotSubTypeMap),
    Ptr(BmOpSlotSubTypePtr),
    Int(BmOpSlotSubTypeInt),
}
pub mod elem_subtype {
    pub const VERT: i32 = 1;
    pub const EDGE: i32 = 2;
    pub const FACE: i32 = 8;
    pub const IS_SINGLE: i32 = 16;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BmoFlagSet {
    pub value: i32,
    pub identifier: &'static str,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BmOpTypeFlag(pub i32);
impl BmOpTypeFlag {
    pub const NOP: Self = Self(0);
    pub const UNTAN_MULTIRES: Self = Self(1 << 0);
    pub const NORMALS_CALC: Self = Self(1 << 1);
    pub const SELECT_FLUSH: Self = Self(1 << 2);
    pub const SELECT_VALIDATE: Self = Self(1 << 3);
    pub const INVALIDATE_CLNOR_ALL: Self = Self(1 << 4);
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BmOpMapValue {
    Empty,
    Elem(BmElem),
    Flt(f32),
    Int(i32),
    Bool(bool),
    Ptr(u64),
}

#[derive(Clone, Debug, PartialEq)]
pub enum BmOpSlotData {
    Bool(bool),
    Int(i32),
    Flt(f32),
    Ptr(Option<u64>),
    Mat(Option<[[f32; 4]; 4]>),
    Vec([f32; 3]),
    ElementBuf(Vec<BmElem>),
    Mapping(HashMap<BmElem, BmOpMapValue>),
}
impl BmOpSlotData {
    fn default_for(t: BmOpSlotType) -> Self {
        match t {
            BmOpSlotType::Bool => Self::Bool(false),
            BmOpSlotType::Int => Self::Int(0),
            BmOpSlotType::Flt => Self::Flt(0.0),
            BmOpSlotType::Ptr => Self::Ptr(None),
            BmOpSlotType::Mat => Self::Mat(None),
            BmOpSlotType::Vec => Self::Vec([0.0; 3]),
            BmOpSlotType::ElementBuf => Self::ElementBuf(Vec::new()),
            BmOpSlotType::Mapping => Self::Mapping(HashMap::new()),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct BmOpSlot {
    pub slot_name: &'static str,
    pub slot_type: BmOpSlotType,
    pub slot_subtype: BmOpSlotSubType,
    pub data: BmOpSlotData,
    pub enum_flags: &'static [BmoFlagSet],
}
impl BmOpSlot {
    fn from_type(t: &BmoSlotType) -> Self {
        let mut data = BmOpSlotData::default_for(t.slot_type);
        if t.slot_type == BmOpSlotType::Int
            && matches!(t.subtype, BmOpSlotSubType::Int(_))
            && !t.enum_flags.is_empty()
        {
            data = BmOpSlotData::Int(t.enum_flags[0].value);
        }
        Self {
            slot_name: t.name,
            slot_type: t.slot_type,
            slot_subtype: t.subtype,
            data,
            enum_flags: t.enum_flags,
        }
    }
    pub fn len(&self) -> usize {
        match &self.data {
            BmOpSlotData::ElementBuf(v) => v.len(),
            BmOpSlotData::Mapping(m) => m.len(),
            BmOpSlotData::Mat(Some(_)) => 4,
            _ => 0,
        }
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
    fn elem_mask(&self) -> i32 {
        match self.slot_subtype {
            BmOpSlotSubType::Elem(m) => m & BM_ALL_NOLOOP as i32,
            _ => 0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BmoSlotType {
    pub name: &'static str,
    pub slot_type: BmOpSlotType,
    pub subtype: BmOpSlotSubType,
    pub enum_flags: &'static [BmoFlagSet],
}
impl BmoSlotType {
    pub const fn new(name: &'static str, slot_type: BmOpSlotType) -> Self {
        Self { name, slot_type, subtype: BmOpSlotSubType::None, enum_flags: &[] }
    }
    pub const fn elem(name: &'static str, mask: i32) -> Self {
        Self {
            name,
            slot_type: BmOpSlotType::ElementBuf,
            subtype: BmOpSlotSubType::Elem(mask),
            enum_flags: &[],
        }
    }
}

pub type BmoExecFn = fn(&mut BmMesh, &mut BmOperator);
pub type BmoInitFn = fn(&mut BmOperator);

#[derive(Clone, Copy)]
pub struct BmOpDefine {
    pub opname: &'static str,
    pub slot_types_in: &'static [BmoSlotType],
    pub slot_types_out: &'static [BmoSlotType],
    pub init: Option<BmoInitFn>,
    pub exec: BmoExecFn,
    pub type_flag: BmOpTypeFlag,
}

#[derive(Clone, Debug, PartialEq)]
pub struct BmOperator {
    pub slots_in: Vec<BmOpSlot>,
    pub slots_out: Vec<BmOpSlot>,
    pub opcode: usize,
    pub type_flag: BmOpTypeFlag,
    pub flag: i32,
}
impl BmOperator {
    pub fn slot_in(&self, name: &str) -> Option<&BmOpSlot> {
        self.slots_in.iter().find(|s| s.slot_name == name)
    }
    pub fn slot_in_mut(&mut self, name: &str) -> Option<&mut BmOpSlot> {
        self.slots_in.iter_mut().find(|s| s.slot_name == name)
    }
    pub fn slot_out(&self, name: &str) -> Option<&BmOpSlot> {
        self.slots_out.iter().find(|s| s.slot_name == name)
    }
    pub fn slot_out_mut(&mut self, name: &str) -> Option<&mut BmOpSlot> {
        self.slots_out.iter_mut().find(|s| s.slot_name == name)
    }
}

/// Error levels (`eBMOpErrorLevel`); higher is more severe.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[repr(i32)]
pub enum BmOpErrorLevel {
    Info = 0,
    Warn = 1,
    Error = 2,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BmOpError {
    pub msg: String,
    /// Opcode of the owning operator, if any.
    pub owner_opcode: Option<usize>,
    pub level: BmOpErrorLevel,
}

/// Mesh state the operator runtime touches: element header flags,
/// tool-flag layers, selection history, active face, error stack.
#[derive(Clone, Debug, Default)]
pub struct BmMesh {
    pub vert_hflag: Vec<u8>,
    pub edge_hflag: Vec<u8>,
    pub face_hflag: Vec<u8>,
    /// Tool flags per element kind: `[element][layer]`.
    pub vert_oflags: Vec<Vec<i16>>,
    pub edge_oflags: Vec<Vec<i16>>,
    pub face_oflags: Vec<Vec<i16>>,
    pub use_toolflags: bool,
    pub toolflag_index: i32,
    pub totflags: usize,
    /// Selection history (element, in order).
    pub selected: Vec<BmElem>,
    pub act_face: Option<usize>,
    /// Error stack; front is the most recent (upstream list head).
    pub errorstack: VecDeque<BmOpError>,
}

impl BmMesh {
    pub fn new(totvert: usize, totedge: usize, totface: usize) -> Self {
        Self {
            vert_hflag: vec![0; totvert],
            edge_hflag: vec![0; totedge],
            face_hflag: vec![0; totface],
            vert_oflags: vec![Vec::new(); totvert],
            edge_oflags: vec![Vec::new(); totedge],
            face_oflags: vec![Vec::new(); totface],
            ..Default::default()
        }
    }
    pub fn totvert(&self) -> usize {
        self.vert_hflag.len()
    }
    pub fn totedge(&self) -> usize {
        self.edge_hflag.len()
    }
    pub fn totface(&self) -> usize {
        self.face_hflag.len()
    }
    fn hflag(&self, ele: BmElem) -> u8 {
        match ele {
            BmElem::Vert(i) => self.vert_hflag[i],
            BmElem::Edge(i) => self.edge_hflag[i],
            BmElem::Face(i) => self.face_hflag[i],
        }
    }
    fn hflag_mut(&mut self, ele: BmElem) -> &mut u8 {
        match ele {
            BmElem::Vert(i) => &mut self.vert_hflag[i],
            BmElem::Edge(i) => &mut self.edge_hflag[i],
            BmElem::Face(i) => &mut self.face_hflag[i],
        }
    }
    fn oflags(&self, ele: BmElem) -> &[i16] {
        match ele {
            BmElem::Vert(i) => &self.vert_oflags[i],
            BmElem::Edge(i) => &self.edge_oflags[i],
            BmElem::Face(i) => &self.face_oflags[i],
        }
    }
    fn oflags_mut(&mut self, ele: BmElem) -> &mut Vec<i16> {
        match ele {
            BmElem::Vert(i) => &mut self.vert_oflags[i],
            BmElem::Edge(i) => &mut self.edge_oflags[i],
            BmElem::Face(i) => &mut self.face_oflags[i],
        }
    }
    fn elems_of_type(&self, htype: u8) -> Vec<BmElem> {
        let mut out = Vec::new();
        if htype & BM_VERT != 0 {
            out.extend((0..self.totvert()).map(BmElem::Vert));
        }
        if htype & BM_EDGE != 0 {
            out.extend((0..self.totedge()).map(BmElem::Edge));
        }
        if htype & BM_FACE != 0 {
            out.extend((0..self.totface()).map(BmElem::Face));
        }
        out
    }
    /// Ensure one tool-flag layer exists (upstream
    /// `BM_mesh_elem_toolflags_ensure`).
    pub fn toolflags_ensure(&mut self) {
        if self.totflags == 0 {
            self.totflags = 1;
            for v in [&mut self.vert_oflags, &mut self.edge_oflags, &mut self.face_oflags] {
                for ele in v.iter_mut() {
                    ele.resize(1, 0);
                }
            }
        }
        self.use_toolflags = true;
    }
}

// ---- tool flag access (current layer) ----
pub fn bmo_elem_flag_test(bm: &BmMesh, ele: BmElem, oflag: i16) -> i16 {
    debug_assert!(bm.use_toolflags);
    bm.oflags(ele)[bm.toolflag_index as usize] & oflag
}
pub fn bmo_elem_flag_test_bool(bm: &BmMesh, ele: BmElem, oflag: i16) -> bool {
    bmo_elem_flag_test(bm, ele, oflag) != 0
}
pub fn bmo_elem_flag_enable(bm: &mut BmMesh, ele: BmElem, oflag: i16) {
    let idx = bm.toolflag_index as usize;
    bm.oflags_mut(ele)[idx] |= oflag;
}
pub fn bmo_elem_flag_disable(bm: &mut BmMesh, ele: BmElem, oflag: i16) {
    let idx = bm.toolflag_index as usize;
    bm.oflags_mut(ele)[idx] &= !oflag;
}

// ---- flag layer stack ----
fn flag_layer_alloc(bm: &mut BmMesh) {
    bm.totflags += 1;
    let n = bm.totflags;
    for v in [&mut bm.vert_oflags, &mut bm.edge_oflags, &mut bm.face_oflags] {
        for ele in v.iter_mut() {
            ele.resize(n, 0);
        }
    }
}
fn flag_layer_free(bm: &mut BmMesh) {
    bm.totflags -= 1;
    let n = bm.totflags;
    for v in [&mut bm.vert_oflags, &mut bm.edge_oflags, &mut bm.face_oflags] {
        for ele in v.iter_mut() {
            ele.truncate(n);
        }
    }
}
fn flag_layer_clear(bm: &mut BmMesh) {
    let idx = bm.totflags - 1;
    for v in [&mut bm.vert_oflags, &mut bm.edge_oflags, &mut bm.face_oflags] {
        for ele in v.iter_mut() {
            ele[idx] = 0;
        }
    }
}

/// Push the operator stack: allocate a fresh flag layer when nesting.
pub fn bmo_push(bm: &mut BmMesh) {
    bm.toolflag_index += 1;
    debug_assert!(bm.totflags > 0);
    if bm.toolflag_index > 0 {
        flag_layer_alloc(bm);
    } else {
        flag_layer_clear(bm);
    }
}
pub fn bmo_pop(bm: &mut BmMesh) {
    if bm.toolflag_index > 0 {
        flag_layer_free(bm);
    }
    bm.toolflag_index -= 1;
}

pub fn bmo_op_flag_enable(op: &mut BmOperator, op_flag: i32) {
    op.flag |= op_flag;
}
pub fn bmo_op_flag_disable(op: &mut BmOperator, op_flag: i32) {
    op.flag &= !op_flag;
}

pub fn bmo_opcode_from_opname(defines: &[BmOpDefine], opname: &str) -> Option<usize> {
    defines.iter().position(|d| d.opname == opname)
}

/// Initialize an operator of the named type. `None` for unknown names.
pub fn bmo_op_init(
    defines: &[BmOpDefine],
    flag: i32,
    opname: &str,
) -> Option<BmOperator> {
    let opcode = bmo_opcode_from_opname(defines, opname)?;
    let def = &defines[opcode];
    let mut op = BmOperator {
        slots_in: def.slot_types_in.iter().map(BmOpSlot::from_type).collect(),
        slots_out: def.slot_types_out.iter().map(BmOpSlot::from_type).collect(),
        opcode,
        type_flag: def.type_flag,
        flag,
    };
    if let Some(init) = def.init {
        init(&mut op);
    }
    Some(op)
}

/// Execute: allocate tool flags on demand, push a layer, run, pop.
/// Edit begin/end run only at the outermost level upstream; their
/// effects are outside this port (see header note).
pub fn bmo_op_exec(defines: &[BmOpDefine], bm: &mut BmMesh, op: &mut BmOperator) {
    bm.toolflags_ensure();
    bmo_push(bm);
    (defines[op.opcode].exec)(bm, op);
    bmo_pop(bm);
}

/// Housekeeping after execution (slots/arena freed upstream; dropping
/// the operator is the equivalent).
pub fn bmo_op_finish(op: BmOperator) {
    drop(op);
}

// ---- slot lookup / copy ----
pub fn bmo_slot_exists(slots: &[BmOpSlot], identifier: &str) -> bool {
    slots.iter().any(|s| s.slot_name == identifier)
}
pub fn bmo_slot_get<'a>(slots: &'a [BmOpSlot], identifier: &str) -> Option<&'a BmOpSlot> {
    slots.iter().find(|s| s.slot_name == identifier)
}
fn slot_get_mut<'a>(slots: &'a mut [BmOpSlot], identifier: &str) -> Option<&'a mut BmOpSlot> {
    slots.iter_mut().find(|s| s.slot_name == identifier)
}

/// Copy a slot's data, filtering element buffers to the destination's
/// element mask when the source may contain other types.
pub fn bmo_slot_copy(src: &BmOpSlot, dst: &mut BmOpSlot) {
    if src.slot_type != dst.slot_type {
        return;
    }
    match (&src.data, &mut dst.data) {
        (BmOpSlotData::ElementBuf(buf), BmOpSlotData::ElementBuf(out)) => {
            let dst_mask = dst.elem_mask();
            let src_mask = src.elem_mask();
            if src_mask | dst_mask == dst_mask {
                *out = buf.clone();
            } else {
                *out = buf
                    .iter()
                    .copied()
                    .filter(|e| e.htype() as i32 & dst_mask != 0)
                    .collect();
            }
        }
        (BmOpSlotData::Mapping(map), BmOpSlotData::Mapping(out)) => {
            for (k, v) in map {
                out.insert(*k, *v);
            }
        }
        _ => dst.data = src.data.clone(),
    }
}

/// Append a buffer slot's elements to another (copy when dst is empty).
pub fn bmo_slot_buffer_append(src: &BmOpSlot, dst: &mut BmOpSlot) {
    if dst.is_empty() {
        bmo_slot_copy(src, dst);
    } else if let (BmOpSlotData::ElementBuf(buf), BmOpSlotData::ElementBuf(out)) =
        (&src.data, &mut dst.data)
    {
        out.extend_from_slice(buf);
    }
}

// ---- scalar slot get/set (type-checked, no-op / zero on mismatch) ----
pub fn bmo_slot_float_set(slots: &mut [BmOpSlot], name: &str, f: f32) {
    if let Some(s) = slot_get_mut(slots, name) {
        if s.slot_type == BmOpSlotType::Flt {
            s.data = BmOpSlotData::Flt(f);
        }
    }
}
pub fn bmo_slot_float_get(slots: &[BmOpSlot], name: &str) -> f32 {
    match bmo_slot_get(slots, name).map(|s| &s.data) {
        Some(BmOpSlotData::Flt(f)) => *f,
        _ => 0.0,
    }
}
pub fn bmo_slot_int_set(slots: &mut [BmOpSlot], name: &str, i: i32) {
    if let Some(s) = slot_get_mut(slots, name) {
        if s.slot_type == BmOpSlotType::Int {
            s.data = BmOpSlotData::Int(i);
        }
    }
}
pub fn bmo_slot_int_get(slots: &[BmOpSlot], name: &str) -> i32 {
    match bmo_slot_get(slots, name).map(|s| &s.data) {
        Some(BmOpSlotData::Int(i)) => *i,
        _ => 0,
    }
}
pub fn bmo_slot_bool_set(slots: &mut [BmOpSlot], name: &str, i: bool) {
    if let Some(s) = slot_get_mut(slots, name) {
        if s.slot_type == BmOpSlotType::Bool {
            s.data = BmOpSlotData::Bool(i);
        }
    }
}
pub fn bmo_slot_bool_get(slots: &[BmOpSlot], name: &str) -> bool {
    matches!(
        bmo_slot_get(slots, name).map(|s| &s.data),
        Some(BmOpSlotData::Bool(true))
    )
}
pub fn bmo_slot_ptr_set(slots: &mut [BmOpSlot], name: &str, p: Option<u64>) {
    if let Some(s) = slot_get_mut(slots, name) {
        if s.slot_type == BmOpSlotType::Ptr {
            s.data = BmOpSlotData::Ptr(p);
        }
    }
}
pub fn bmo_slot_ptr_get(slots: &[BmOpSlot], name: &str) -> Option<u64> {
    match bmo_slot_get(slots, name).map(|s| &s.data) {
        Some(BmOpSlotData::Ptr(p)) => *p,
        _ => None,
    }
}
pub fn bmo_slot_vec_set(slots: &mut [BmOpSlot], name: &str, vec: [f32; 3]) {
    if let Some(s) = slot_get_mut(slots, name) {
        if s.slot_type == BmOpSlotType::Vec {
            s.data = BmOpSlotData::Vec(vec);
        }
    }
}
pub fn bmo_slot_vec_get(slots: &[BmOpSlot], name: &str) -> [f32; 3] {
    match bmo_slot_get(slots, name).map(|s| &s.data) {
        Some(BmOpSlotData::Vec(v)) => *v,
        _ => [0.0; 3],
    }
}
/// Store a matrix (size 3 or 4) in 4x4 form; invalid sizes store zero.
pub fn bmo_slot_mat_set(slots: &mut [BmOpSlot], name: &str, mat: &[f32], size: usize) {
    if let Some(s) = slot_get_mut(slots, name) {
        if s.slot_type != BmOpSlotType::Mat {
            return;
        }
        let mut m = [[0.0f32; 4]; 4];
        if size == 4 && mat.len() >= 16 {
            for i in 0..4 {
                m[i].copy_from_slice(&mat[i * 4..i * 4 + 4]);
            }
        } else if size == 3 && mat.len() >= 9 {
            for i in 0..3 {
                m[i][..3].copy_from_slice(&mat[i * 3..i * 3 + 3]);
            }
            m[3][3] = 1.0;
        }
        s.data = BmOpSlotData::Mat(Some(m));
    }
}
/// 4x4 matrix, identity when unset.
pub fn bmo_slot_mat4_get(slots: &[BmOpSlot], name: &str) -> [[f32; 4]; 4] {
    match bmo_slot_get(slots, name).map(|s| &s.data) {
        Some(BmOpSlotData::Mat(Some(m))) => *m,
        _ => {
            let mut m = [[0.0f32; 4]; 4];
            for i in 0..4 {
                m[i][i] = 1.0;
            }
            m
        }
    }
}
pub fn bmo_slot_mat3_get(slots: &[BmOpSlot], name: &str) -> [[f32; 3]; 3] {
    let m4 = bmo_slot_mat4_get(slots, name);
    let mut m = [[0.0f32; 3]; 3];
    for i in 0..3 {
        m[i].copy_from_slice(&m4[i][..3]);
    }
    m
}
/// Copy of an element buffer (`BMO_slot_as_arrayN`).
pub fn bmo_slot_as_array(slots: &[BmOpSlot], name: &str) -> Vec<BmElem> {
    match bmo_slot_get(slots, name).map(|s| &s.data) {
        Some(BmOpSlotData::ElementBuf(v)) => v.clone(),
        _ => Vec::new(),
    }
}

// ---- flag counting / clearing ----
fn mesh_flag_count(bm: &BmMesh, htype: u8, oflag: i16, test_for_enabled: bool) -> usize {
    bm.elems_of_type(htype)
        .into_iter()
        .filter(|&e| bmo_elem_flag_test_bool(bm, e, oflag) == test_for_enabled)
        .count()
}
pub fn bmo_mesh_enabled_flag_count(bm: &BmMesh, htype: u8, oflag: i16) -> usize {
    mesh_flag_count(bm, htype, oflag, true)
}
pub fn bmo_mesh_disabled_flag_count(bm: &BmMesh, htype: u8, oflag: i16) -> usize {
    mesh_flag_count(bm, htype, oflag, false)
}
pub fn bmo_mesh_flag_disable_all(bm: &mut BmMesh, htype: u8, oflag: i16) {
    for ele in bm.elems_of_type(htype) {
        bmo_elem_flag_disable(bm, ele, oflag);
    }
}

/// Remap selection history and active face through element maps,
/// dropping entries that map to nothing (or become unselected when
/// `check_select`).
pub fn bmo_mesh_selected_remap(
    bm: &mut BmMesh,
    vert_map: &HashMap<BmElem, BmOpMapValue>,
    edge_map: &HashMap<BmElem, BmOpMapValue>,
    face_map: &HashMap<BmElem, BmOpMapValue>,
    check_select: bool,
) {
    let lookup = |ele: BmElem| -> Option<BmElem> {
        let map = match ele {
            BmElem::Vert(_) => vert_map,
            BmElem::Edge(_) => edge_map,
            BmElem::Face(_) => face_map,
        };
        match map.get(&ele) {
            Some(BmOpMapValue::Elem(e)) => Some(*e),
            _ => None,
        }
    };
    let old = std::mem::take(&mut bm.selected);
    for ele in old {
        if let Some(new) = lookup(ele) {
            if !check_select || bm.hflag(new) & BM_ELEM_SELECT != 0 {
                bm.selected.push(new);
            }
        }
    }
    if let Some(act) = bm.act_face {
        if let Some(BmElem::Face(f)) = lookup(BmElem::Face(act)) {
            bm.act_face = Some(f);
        }
    }
}

// ---- buffer / mapping slots ----
pub fn bmo_slot_buffer_len(slots: &[BmOpSlot], name: &str) -> usize {
    match bmo_slot_get(slots, name) {
        Some(s) if s.slot_type == BmOpSlotType::ElementBuf => s.len(),
        _ => 0,
    }
}
pub fn bmo_slot_map_len(slots: &[BmOpSlot], name: &str) -> usize {
    match bmo_slot_get(slots, name) {
        Some(s) if s.slot_type == BmOpSlotType::Mapping => s.len(),
        _ => 0,
    }
}
pub fn bmo_slot_map_insert(slot: &mut BmOpSlot, ele: BmElem, data: BmOpMapValue) {
    debug_assert_eq!(slot.slot_type, BmOpSlotType::Mapping);
    if let BmOpSlotData::Mapping(m) = &mut slot.data {
        m.insert(ele, data);
    }
}
/// Flag every element key in a mapping slot (matching `htype`).
pub fn bmo_slot_map_to_flag(
    bm: &mut BmMesh,
    slots: &[BmOpSlot],
    name: &str,
    htype: u8,
    oflag: i16,
) {
    if let Some(BmOpSlotData::Mapping(m)) = bmo_slot_get(slots, name).map(|s| &s.data) {
        let keys: Vec<BmElem> = m.keys().copied().collect();
        for ele in keys {
            if ele.htype() & htype != 0 {
                bmo_elem_flag_enable(bm, ele, oflag);
            }
        }
    }
}
/// Allocate a buffer slot of `len` elements (zero-filled upstream;
/// here resized with a placeholder the caller overwrites).
pub fn bmo_slot_buffer_alloc(slots: &mut [BmOpSlot], name: &str, len: usize) -> bool {
    match slot_get_mut(slots, name) {
        Some(s) if s.slot_type == BmOpSlotType::ElementBuf => {
            s.data = BmOpSlotData::ElementBuf(vec![BmElem::Vert(0); len]);
            true
        }
        _ => false,
    }
}
fn slot_buffer_set(slots: &mut [BmOpSlot], name: &str, elems: Vec<BmElem>) {
    if let Some(s) = slot_get_mut(slots, name) {
        if s.slot_type == BmOpSlotType::ElementBuf {
            s.data = BmOpSlotData::ElementBuf(elems);
        }
    }
}
/// Copy all elements of the given types into a slot.
pub fn bmo_slot_buffer_from_all(bm: &BmMesh, slots: &mut [BmOpSlot], name: &str, htype: u8) {
    slot_buffer_set(slots, name, bm.elems_of_type(htype));
}

fn slot_buffer_from_hflag(
    bm: &BmMesh,
    op_flag: i32,
    slots: &mut [BmOpSlot],
    name: &str,
    htype: u8,
    hflag: u8,
    test_for_enabled: bool,
) {
    let respect_hide = op_flag & BMO_FLAG_RESPECT_HIDE != 0 && hflag & BM_ELEM_HIDDEN == 0;
    let elems = bm
        .elems_of_type(htype)
        .into_iter()
        .filter(|&e| {
            (!respect_hide || bm.hflag(e) & BM_ELEM_HIDDEN == 0)
                && (bm.hflag(e) & hflag != 0) == test_for_enabled
        })
        .collect();
    slot_buffer_set(slots, name, elems);
}
pub fn bmo_slot_buffer_from_enabled_hflag(
    bm: &BmMesh, op: &BmOperator, slots: &mut [BmOpSlot], name: &str, htype: u8, hflag: u8,
) {
    slot_buffer_from_hflag(bm, op.flag, slots, name, htype, hflag, true);
}
pub fn bmo_slot_buffer_from_disabled_hflag(
    bm: &BmMesh, op: &BmOperator, slots: &mut [BmOpSlot], name: &str, htype: u8, hflag: u8,
) {
    slot_buffer_from_hflag(bm, op.flag, slots, name, htype, hflag, false);
}

fn slot_buffer_from_flag(
    bm: &BmMesh,
    slots: &mut [BmOpSlot],
    name: &str,
    htype: u8,
    oflag: i16,
    test_for_enabled: bool,
) {
    let elems = bm
        .elems_of_type(htype)
        .into_iter()
        .filter(|&e| bmo_elem_flag_test_bool(bm, e, oflag) == test_for_enabled)
        .collect();
    slot_buffer_set(slots, name, elems);
}
pub fn bmo_slot_buffer_from_enabled_flag(
    bm: &BmMesh, slots: &mut [BmOpSlot], name: &str, htype: u8, oflag: i16,
) {
    slot_buffer_from_flag(bm, slots, name, htype, oflag, true);
}
pub fn bmo_slot_buffer_from_disabled_flag(
    bm: &BmMesh, slots: &mut [BmOpSlot], name: &str, htype: u8, oflag: i16,
) {
    slot_buffer_from_flag(bm, slots, name, htype, oflag, false);
}

pub fn bmo_slot_buffer_from_single(slot: &mut BmOpSlot, ele: BmElem) {
    debug_assert_eq!(slot.slot_type, BmOpSlotType::ElementBuf);
    debug_assert!(matches!(slot.slot_subtype, BmOpSlotSubType::Elem(m) if m & elem_subtype::IS_SINGLE != 0));
    slot.data = BmOpSlotData::ElementBuf(vec![ele]);
}
pub fn bmo_slot_buffer_from_array(slot: &mut BmOpSlot, elems: &[BmElem]) {
    debug_assert_eq!(slot.slot_type, BmOpSlotType::ElementBuf);
    slot.data = BmOpSlotData::ElementBuf(elems.to_vec());
}
pub fn bmo_slot_buffer_get_single(slot: &BmOpSlot) -> Option<BmElem> {
    match &slot.data {
        BmOpSlotData::ElementBuf(v) => v.first().copied(),
        _ => None,
    }
}
pub fn bmo_slot_buffer_get_first(slots: &[BmOpSlot], name: &str) -> Option<BmElem> {
    bmo_slot_get(slots, name).and_then(bmo_slot_buffer_get_single)
}

/// Header-flag a buffer's elements. Hidden wins over select; hidden
/// geometry is never made selected. `do_flush` propagation is reduced
/// to the element itself (see header note).
pub fn bmo_slot_buffer_hflag_enable(
    bm: &mut BmMesh,
    slots: &[BmOpSlot],
    name: &str,
    htype: u8,
    mut hflag: u8,
    _do_flush: bool,
) {
    if hflag & BM_ELEM_SELECT != 0 && hflag & BM_ELEM_HIDDEN != 0 {
        hflag &= !BM_ELEM_SELECT;
    }
    let elems = bmo_slot_as_array(slots, name);
    for ele in elems {
        if ele.htype() & htype == 0 {
            continue;
        }
        let mut flag_final = hflag;
        if hflag & BM_ELEM_SELECT != 0 && bm.hflag(ele) & BM_ELEM_HIDDEN != 0 {
            flag_final &= !BM_ELEM_SELECT;
        }
        *bm.hflag_mut(ele) |= flag_final;
    }
}
pub fn bmo_slot_buffer_hflag_disable(
    bm: &mut BmMesh,
    slots: &[BmOpSlot],
    name: &str,
    htype: u8,
    hflag: u8,
    _do_flush: bool,
) {
    for ele in bmo_slot_as_array(slots, name) {
        if ele.htype() & htype != 0 {
            *bm.hflag_mut(ele) &= !hflag;
        }
    }
}
pub fn bmo_slot_buffer_flag_enable(
    bm: &mut BmMesh,
    slots: &[BmOpSlot],
    name: &str,
    htype: u8,
    oflag: i16,
) {
    for ele in bmo_slot_as_array(slots, name) {
        if ele.htype() & htype != 0 {
            bmo_elem_flag_enable(bm, ele, oflag);
        }
    }
}
pub fn bmo_slot_buffer_flag_disable(
    bm: &mut BmMesh,
    slots: &[BmOpSlot],
    name: &str,
    htype: u8,
    oflag: i16,
) {
    for ele in bmo_slot_as_array(slots, name) {
        if ele.htype() & htype != 0 {
            bmo_elem_flag_disable(bm, ele, oflag);
        }
    }
}

// ---- slot iteration ----
#[derive(Clone, Debug)]
pub struct BmoIter {
    items: Vec<(BmElem, Option<BmOpMapValue>)>,
    cur: usize,
    restrictmask: u8,
    last_value: Option<BmOpMapValue>,
}
impl BmoIter {
    pub fn new(slots: &[BmOpSlot], name: &str, restrictmask: u8) -> Self {
        let items = match bmo_slot_get(slots, name).map(|s| &s.data) {
            Some(BmOpSlotData::ElementBuf(v)) => v.iter().map(|&e| (e, None)).collect(),
            Some(BmOpSlotData::Mapping(m)) => {
                m.iter().map(|(&k, &v)| (k, Some(v))).collect()
            }
            _ => Vec::new(),
        };
        Self { items, cur: 0, restrictmask, last_value: None }
    }
    pub fn map_value(&self) -> Option<BmOpMapValue> {
        self.last_value
    }
    pub fn map_value_float(&self) -> f32 {
        match self.last_value {
            Some(BmOpMapValue::Flt(f)) => f,
            _ => 0.0,
        }
    }
    pub fn map_value_int(&self) -> i32 {
        match self.last_value {
            Some(BmOpMapValue::Int(i)) => i,
            _ => 0,
        }
    }
    pub fn map_value_bool(&self) -> bool {
        matches!(self.last_value, Some(BmOpMapValue::Bool(true)))
    }
    pub fn map_value_elem(&self) -> Option<BmElem> {
        match self.last_value {
            Some(BmOpMapValue::Elem(e)) => Some(e),
            _ => None,
        }
    }
}
impl Iterator for BmoIter {
    type Item = BmElem;
    fn next(&mut self) -> Option<BmElem> {
        while self.cur < self.items.len() {
            let (ele, val) = self.items[self.cur];
            self.cur += 1;
            if self.restrictmask == 0 || ele.htype() & self.restrictmask != 0 {
                self.last_value = val;
                return Some(ele);
            }
        }
        self.last_value = None;
        None
    }
}

// ---- error stack ----
pub fn bmo_error_clear(bm: &mut BmMesh) {
    bm.errorstack.clear();
}
pub fn bmo_error_raise(
    bm: &mut BmMesh,
    owner_opcode: Option<usize>,
    level: BmOpErrorLevel,
    msg: impl Into<String>,
) {
    bm.errorstack.push_front(BmOpError { msg: msg.into(), owner_opcode, level });
}
pub fn bmo_error_occurred_at_level(bm: &BmMesh, level: BmOpErrorLevel) -> bool {
    bm.errorstack.iter().any(|e| e.level == level)
}
pub fn bmo_error_get(bm: &BmMesh) -> Option<&BmOpError> {
    bm.errorstack.front()
}
/// First error at or above `level` (most recent first).
pub fn bmo_error_get_at_level(bm: &BmMesh, level: BmOpErrorLevel) -> Option<&BmOpError> {
    bm.errorstack.iter().find(|e| e.level >= level)
}
pub fn bmo_error_pop(bm: &mut BmMesh) -> Option<BmOpError> {
    bm.errorstack.pop_front()
}

// ---- formatted init/call ----
/// Typed stand-in for one vararg of `BMO_op_initf`/`BMO_op_callf`.
#[derive(Clone, Debug, PartialEq)]
pub enum BmOpArg {
    Bool(bool),
    Int(i32),
    Float(f32),
    Ptr(Option<u64>),
    Vec([f32; 3]),
    /// Matrix values plus size (3 or 4).
    Mat(Vec<f32>, usize),
    /// Single element (`%e`).
    Elem(BmElem),
    /// Element buffer (`%eb`).
    ElemBuf(Vec<BmElem>),
    /// Copy from another operator's slot (`%s` in / `%S` out); the
    /// source operator is passed separately to `bmo_op_vinitf`.
    SlotCopy(String),
    /// Header/tool flag value for `%hv`/`%fv` style codes.
    Flag(i32),
}

/// Parse and apply a format string like
/// `"delete context=%i geom=%hv"`. Codes: `b i f p v m3 m4 e eb s S`,
/// and element-buffer selectors `a` (all), `h`/`H` (header flag on/off),
/// `f`/`F` (tool flag on/off) followed by any of `v e f` type letters.
/// Returns the initialized operator, or `None` on a parse error.
pub fn bmo_op_vinitf(
    defines: &[BmOpDefine],
    bm: &mut BmMesh,
    flag: i32,
    fmt: &str,
    args: &mut VecDeque<BmOpArg>,
    other: Option<&BmOperator>,
) -> Option<BmOperator> {
    let mut parts = fmt.splitn(2, ' ');
    let opname = parts.next()?;
    let rest = parts.next().unwrap_or("");
    let mut op = bmo_op_init(defines, flag, opname)?;
    for token in rest.split_whitespace() {
        let (slot_name, code) = token.split_once("=%")?;
        if !bmo_slot_exists(&op.slots_in, slot_name) {
            return None;
        }
        let chars: Vec<char> = code.chars().collect();
        match chars[0] {
            'm' => {
                let size = match chars.get(1) {
                    Some('3') => 3,
                    Some('4') => 4,
                    _ => return None,
                };
                match args.pop_front() {
                    Some(BmOpArg::Mat(values, _)) => {
                        bmo_slot_mat_set(&mut op.slots_in, slot_name, &values, size)
                    }
                    _ => return None,
                }
            }
            'v' => match args.pop_front() {
                Some(BmOpArg::Vec(v)) => bmo_slot_vec_set(&mut op.slots_in, slot_name, v),
                _ => return None,
            },
            'e' => {
                if chars.get(1) == Some(&'b') {
                    match args.pop_front() {
                        Some(BmOpArg::ElemBuf(buf)) => {
                            let slot = op.slot_in_mut(slot_name)?;
                            bmo_slot_buffer_from_array(slot, &buf);
                        }
                        _ => return None,
                    }
                } else {
                    match args.pop_front() {
                        Some(BmOpArg::Elem(ele)) => {
                            let slot = op.slot_in_mut(slot_name)?;
                            bmo_slot_buffer_from_single(slot, ele);
                        }
                        _ => return None,
                    }
                }
            }
            's' | 'S' => {
                let other = other?;
                match args.pop_front() {
                    Some(BmOpArg::SlotCopy(src_name)) => {
                        let src = if chars[0] == 's' {
                            other.slot_in(&src_name)?.clone()
                        } else {
                            other.slot_out(&src_name)?.clone()
                        };
                        let dst = op.slot_in_mut(slot_name)?;
                        bmo_slot_copy(&src, dst);
                    }
                    _ => return None,
                }
            }
            'i' => match args.pop_front() {
                Some(BmOpArg::Int(i)) => bmo_slot_int_set(&mut op.slots_in, slot_name, i),
                _ => return None,
            },
            'b' => match args.pop_front() {
                Some(BmOpArg::Bool(b)) => bmo_slot_bool_set(&mut op.slots_in, slot_name, b),
                Some(BmOpArg::Int(i)) => {
                    bmo_slot_bool_set(&mut op.slots_in, slot_name, i != 0)
                }
                _ => return None,
            },
            'p' => match args.pop_front() {
                Some(BmOpArg::Ptr(p)) => bmo_slot_ptr_set(&mut op.slots_in, slot_name, p),
                _ => return None,
            },
            'f' | 'F' | 'h' | 'H' | 'a' => {
                if chars.len() == 1 {
                    // Bare %f is a float.
                    match args.pop_front() {
                        Some(BmOpArg::Float(f)) => {
                            bmo_slot_float_set(&mut op.slots_in, slot_name, f)
                        }
                        _ => return None,
                    }
                    continue;
                }
                let mut htype = 0u8;
                for &c in &chars[1..] {
                    let bit = match c {
                        'f' => BM_FACE,
                        'e' => BM_EDGE,
                        'v' => BM_VERT,
                        _ => return None,
                    };
                    if htype & bit != 0 {
                        return None; // duplicated type letter
                    }
                    htype |= bit;
                }
                match chars[0] {
                    'a' => {
                        if op.flag & BMO_FLAG_RESPECT_HIDE == 0 {
                            bmo_slot_buffer_from_all(bm, &mut op.slots_in, slot_name, htype);
                        } else {
                            let flag = op.flag;
                            slot_buffer_from_hflag(
                                bm, flag, &mut op.slots_in, slot_name, htype,
                                BM_ELEM_HIDDEN, false,
                            );
                        }
                    }
                    kind => {
                        let flag_val = match args.pop_front() {
                            Some(BmOpArg::Flag(v)) => v,
                            Some(BmOpArg::Int(v)) => v,
                            _ => return None,
                        };
                        match kind {
                            'h' => slot_buffer_from_hflag(
                                bm, op.flag, &mut op.slots_in, slot_name, htype,
                                flag_val as u8, true,
                            ),
                            'H' => slot_buffer_from_hflag(
                                bm, op.flag, &mut op.slots_in, slot_name, htype,
                                flag_val as u8, false,
                            ),
                            'f' => slot_buffer_from_flag(
                                bm, &mut op.slots_in, slot_name, htype, flag_val as i16, true,
                            ),
                            _ => slot_buffer_from_flag(
                                bm, &mut op.slots_in, slot_name, htype, flag_val as i16, false,
                            ),
                        }
                    }
                }
            }
            _ => return None,
        }
    }
    Some(op)
}

/// Initialize, execute and finish in one call (`BMO_op_callf`).
pub fn bmo_op_callf(
    defines: &[BmOpDefine],
    bm: &mut BmMesh,
    flag: i32,
    fmt: &str,
    args: &mut VecDeque<BmOpArg>,
    other: Option<&BmOperator>,
) -> bool {
    match bmo_op_vinitf(defines, bm, flag, fmt, args, other) {
        Some(mut op) => {
            bmo_op_exec(defines, bm, &mut op);
            bmo_op_finish(op);
            true
        }
        None => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn delete_exec(bm: &mut BmMesh, op: &mut BmOperator) {
        // Stand-in body: flag the input geom, report via output slot.
        let geom = bmo_slot_as_array(&op.slots_in, "geom");
        bm.toolflags_ensure();
        for ele in &geom {
            bmo_elem_flag_enable(bm, *ele, 1);
        }
        if let Some(out) = op.slot_out_mut("geom.out") {
            out.data = BmOpSlotData::ElementBuf(geom);
        }
    }
    const DEFINES: &[BmOpDefine] = &[BmOpDefine {
        opname: "delete",
        slot_types_in: &[
            BmoSlotType::elem("geom", elem_subtype::VERT | elem_subtype::EDGE | elem_subtype::FACE),
            BmoSlotType {
                name: "context",
                slot_type: BmOpSlotType::Int,
                subtype: BmOpSlotSubType::Int(BmOpSlotSubTypeInt::Enum),
                enum_flags: &[BmoFlagSet { value: 5, identifier: "FACES" }],
            },
            BmoSlotType::new("factor", BmOpSlotType::Flt),
        ],
        slot_types_out: &[BmoSlotType::elem("geom.out", elem_subtype::FACE)],
        init: None,
        exec: delete_exec,
        type_flag: BmOpTypeFlag::NORMALS_CALC,
    }];

    #[test]
    fn init_exec_finish_and_format() {
        let mut bm = BmMesh::new(4, 4, 1);
        bm.vert_hflag[0] = BM_ELEM_SELECT;
        bm.vert_hflag[1] = BM_ELEM_SELECT | BM_ELEM_HIDDEN;
        bm.face_hflag[0] = BM_ELEM_SELECT;
        let mut args = VecDeque::from([
            BmOpArg::Int(3),
            BmOpArg::Flag(BM_ELEM_SELECT as i32),
            BmOpArg::Float(0.5),
        ]);
        let mut op = bmo_op_vinitf(
            DEFINES,
            &mut bm,
            BMO_FLAG_DEFAULTS,
            "delete context=%i geom=%hvf factor=%f",
            &mut args,
            None,
        )
        .unwrap();
        assert_eq!(bmo_slot_int_get(&op.slots_in, "context"), 3);
        // Hidden selected vert excluded (respect-hide), face included.
        assert_eq!(
            bmo_slot_as_array(&op.slots_in, "geom"),
            vec![BmElem::Vert(0), BmElem::Face(0)]
        );
        assert_eq!(bmo_slot_float_get(&op.slots_in, "factor"), 0.5);
        bmo_op_exec(DEFINES, &mut bm, &mut op);
        assert_eq!(bmo_slot_buffer_len(&op.slots_out, "geom.out"), 2);
        assert_eq!(bm.toolflag_index, 0);
        bmo_op_finish(op);
        // Unknown op / bad code fail.
        let mut args = VecDeque::new();
        assert!(bmo_op_vinitf(DEFINES, &mut bm, 0, "nope", &mut args, None).is_none());
        assert!(!bmo_op_callf(DEFINES, &mut bm, 0, "delete geom=%hv", &mut VecDeque::new(), None));
    }

    #[test]
    fn enum_default_copy_and_errors() {
        let mut bm = BmMesh::new(2, 1, 1);
        let op = bmo_op_init(DEFINES, BMO_FLAG_DEFAULTS, "delete").unwrap();
        assert_eq!(bmo_slot_int_get(&op.slots_in, "context"), 5);
        // Copy with element filtering: geom (all) -> geom.out (faces).
        let mut src = op.slot_in("geom").unwrap().clone();
        src.data = BmOpSlotData::ElementBuf(vec![BmElem::Vert(0), BmElem::Face(0)]);
        let mut dst = op.slot_out("geom.out").unwrap().clone();
        bmo_slot_copy(&src, &mut dst);
        assert_eq!(dst.data, BmOpSlotData::ElementBuf(vec![BmElem::Face(0)]));
        // Error stack is most-recent-first.
        bmo_error_raise(&mut bm, Some(0), BmOpErrorLevel::Warn, "first");
        bmo_error_raise(&mut bm, Some(0), BmOpErrorLevel::Error, "second");
        assert!(bmo_error_occurred_at_level(&bm, BmOpErrorLevel::Warn));
        assert_eq!(bmo_error_get(&bm).unwrap().msg, "second");
        assert_eq!(bmo_error_pop(&mut bm).unwrap().msg, "second");
        bmo_error_clear(&mut bm);
        assert!(bmo_error_get(&bm).is_none());
        // Mat round-trip and identity default.
        let mut slots = op.slots_in.clone();
        assert_eq!(bmo_slot_mat4_get(&slots, "factor")[0][0], 1.0);
        slots.push(BmOpSlot {
            slot_name: "mat",
            slot_type: BmOpSlotType::Mat,
            slot_subtype: BmOpSlotSubType::None,
            data: BmOpSlotData::Mat(None),
            enum_flags: &[],
        });
        bmo_slot_mat_set(&mut slots, "mat", &[1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], 3);
        assert_eq!(bmo_slot_mat4_get(&slots, "mat")[3][3], 1.0);
    }
}

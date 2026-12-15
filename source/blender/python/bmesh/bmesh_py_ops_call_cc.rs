//! Conversion of upstream Blender file `source/blender/python/bmesh/bmesh_py_ops_call.cc` (commit 7d892b4e).
//! Python bridge logic over stand-ins; the CPython C-API runtime itself
//! is a named omission where noted in STATUS.
//!
//! This is the `__call__` of `bmesh.ops.<op>(...)`: keyword arguments
//! are converted into operator input slots (`bpy_slot_from_py`), the
//! operator executes, and output slots are converted back into a dict
//! (`bpy_slot_to_py`), with `.out` stripped from output names.

pub const ORIGINAL_PATH: &str = "source/blender/python/bmesh/bmesh_py_ops_call.cc";
pub const ORIGINAL_LINES: u32 = 870;
pub const STATUS: &str =
    "written-partial: CPython C-API runtime (PyObject type checks, dict/set/sequence iteration, PyErr formatting, mathutils Matrix/Vector objects); operator execution and slot storage in bmesh (BMO_*)";

use std::collections::BTreeMap;

// Element header types (`BMHeader.htype`).
pub const BM_VERT: u8 = 1;
pub const BM_EDGE: u8 = 2;
pub const BM_LOOP: u8 = 4;
pub const BM_FACE: u8 = 8;
pub const BM_ALL: u8 = BM_VERT | BM_EDGE | BM_LOOP | BM_FACE;
pub const BM_ALL_NOLOOP: u8 = BM_VERT | BM_EDGE | BM_FACE;

pub const BMO_OP_MAX_SLOTS: usize = 21;
pub const MAX_SLOTNAME: usize = 32;
/// `BMO_OP_SLOT_SUBTYPE_ELEM_IS_SINGLE` (`BM_FACE << 1`).
pub const ELEM_IS_SINGLE: u8 = BM_FACE << 1;

/// `(BMVert/BMEdge/BMFace/BMLoop)`-style name for an htype mask
/// (`BPy_BMElem_StringFromHType`).
pub fn string_from_htype(htype: u8) -> String {
    let mut names: Vec<&str> = Vec::new();
    if htype & BM_VERT != 0 {
        names.push("BMVert");
    }
    if htype & BM_EDGE != 0 {
        names.push("BMEdge");
    }
    if htype & BM_FACE != 0 {
        names.push("BMFace");
    }
    if htype & BM_LOOP != 0 {
        names.push("BMLoop");
    }
    format!("({})", names.join("/"))
}

fn truncate_200(s: &str) -> &str {
    if s.len() <= 200 {
        s
    } else {
        let mut end = 200;
        while !s.is_char_boundary(end) {
            end -= 1;
        }
        &s[..end]
    }
}

/// Python exception stand-in: kind plus formatted message, mirroring
/// the `PyErr_Format` calls upstream (all `%.200s`-truncated).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PyError {
    pub kind: &'static str,
    pub message: String,
}
impl PyError {
    pub fn type_error(message: String) -> Self {
        Self { kind: "TypeError", message }
    }
    pub fn value_error(message: String) -> Self {
        Self { kind: "ValueError", message }
    }
    pub fn runtime_error(message: String) -> Self {
        Self { kind: "RuntimeError", message }
    }
    pub fn not_implemented(message: String) -> Self {
        Self { kind: "NotImplementedError", message }
    }
}

/// BMesh element stand-in: owning mesh id (`None` = invalidated),
/// header type, and element id.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct BmElem {
    pub bm: Option<u64>,
    pub htype: u8,
    pub id: u64,
}
impl BmElem {
    pub fn type_name(&self) -> &'static str {
        match self.htype {
            BM_VERT => "BMVert",
            BM_EDGE => "BMEdge",
            BM_FACE => "BMFace",
            BM_LOOP => "BMLoop",
            _ => "BMElem",
        }
    }
}

/// Element sequence stand-in (`bm.verts`/`bm.edges`/`bm.faces` or a
/// sub-sequence such as `face.verts`): owning mesh, element htype, and
/// the elements it yields (`from_all` marks whole-mesh sequences).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BmElemSeq {
    pub bm: Option<u64>,
    pub htype: u8,
    pub elems: Vec<BmElem>,
    pub from_all: bool,
}

/// Python value stand-in covering the shapes slot conversion accepts.
#[derive(Clone, Debug, PartialEq)]
pub enum PyValue {
    None,
    Bool(bool),
    Int(i64),
    Float(f64),
    Str(String),
    /// mathutils Matrix: row-major values plus dimensions.
    Matrix { values: Vec<f32>, rows: usize, cols: usize },
    /// mathutils Vector / plain sequence of numbers.
    Vector(Vec<f64>),
    Elem(BmElem),
    ElemSeq(BmElemSeq),
    List(Vec<PyValue>),
    Dict(Vec<(PyValue, PyValue)>),
    Set(Vec<PyValue>),
    /// Anything else, by Python type name.
    Other(String),
}
impl PyValue {
    pub fn type_name(&self) -> String {
        match self {
            PyValue::None => "NoneType".into(),
            PyValue::Bool(_) => "bool".into(),
            PyValue::Int(_) => "int".into(),
            PyValue::Float(_) => "float".into(),
            PyValue::Str(_) => "str".into(),
            PyValue::Matrix { .. } => "Matrix".into(),
            PyValue::Vector(_) => "Vector".into(),
            PyValue::Elem(elem) => elem.type_name().into(),
            PyValue::ElemSeq(_) => "BMElemSeq".into(),
            PyValue::List(_) => "list".into(),
            PyValue::Dict(_) => "dict".into(),
            PyValue::Set(_) => "set".into(),
            PyValue::Other(name) => name.clone(),
        }
    }
    /// `PyC_Long_AsBool`: True/False or 0/1 only.
    pub fn as_bool_strict(&self) -> Option<bool> {
        match self {
            PyValue::Bool(b) => Some(*b),
            PyValue::Int(0) => Some(false),
            PyValue::Int(1) => Some(true),
            _ => None,
        }
    }
    /// `PyC_Long_AsI32`.
    pub fn as_i32(&self) -> Option<i32> {
        match self {
            PyValue::Bool(b) => Some(i32::from(*b)),
            PyValue::Int(i) => i32::try_from(*i).ok(),
            _ => None,
        }
    }
    /// `PyFloat_AsDouble` (ints accepted, as in Python).
    pub fn as_f64(&self) -> Option<f64> {
        match self {
            PyValue::Bool(b) => Some(if *b { 1.0 } else { 0.0 }),
            PyValue::Int(i) => Some(*i as f64),
            PyValue::Float(f) => Some(*f),
            _ => None,
        }
    }
}

/// Slot types (`BMO_OP_SLOT_*`, values as upstream).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SlotType {
    Bool = 1,
    Int = 2,
    Float = 3,
    Ptr = 4,
    Mat = 5,
    Vec = 8,
    ElementBuf = 9,
    Mapping = 10,
}

/// Int subtypes (`BMO_OP_SLOT_SUBTYPE_INT_*`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IntSubtype {
    Plain,
    Enum,
    Flag,
}

/// Mapping subtypes (`BMO_OP_SLOT_SUBTYPE_MAP_*`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MapSubtype {
    Empty,
    Elem,
    Float,
    Int,
    Bool,
    Internal,
}
impl MapSubtype {
    pub fn code(&self) -> i32 {
        match self {
            MapSubtype::Empty => 64,
            MapSubtype::Elem => 65,
            MapSubtype::Float => 66,
            MapSubtype::Int => 67,
            MapSubtype::Bool => 68,
            MapSubtype::Internal => 69,
        }
    }
}

/// Enum/flag item (`PyC_FlagSet` / `BMO_FlagSet`, same layout upstream).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FlagItem {
    pub identifier: String,
    pub value: i32,
}

/// Converted slot payload.
#[derive(Clone, Debug, PartialEq)]
pub enum SlotData {
    Bool(bool),
    Int(i32),
    Float(f32),
    /// 3x3 or 4x4 matrix, row-major, stored at the given size.
    Matrix { values: Vec<f32>, size: usize },
    Vector([f32; 3]),
    Ptr,
    ElementBuf(Vec<BmElem>),
    MapElem(BTreeMap<BmElem, BmElem>),
    MapFloat(BTreeMap<BmElem, f32>),
    MapInt(BTreeMap<BmElem, i32>),
    MapBool(BTreeMap<BmElem, bool>),
    MapEmpty(Vec<BmElem>),
    MapInternal,
}

/// One operator slot (`BMOpSlot` stand-in).
#[derive(Clone, Debug, PartialEq)]
pub struct OpSlot {
    pub name: String,
    pub slot_type: SlotType,
    pub int_subtype: IntSubtype,
    /// Element subtype mask, possibly with `ELEM_IS_SINGLE`.
    pub elem_subtype: u8,
    pub map_subtype: MapSubtype,
    pub enum_flags: Vec<FlagItem>,
    /// Vector length for output conversion (`slot->len`).
    pub len: usize,
    pub data: Option<SlotData>,
}
impl OpSlot {
    pub fn new(name: &str, slot_type: SlotType) -> Self {
        Self {
            name: name.to_string(),
            slot_type,
            int_subtype: IntSubtype::Plain,
            elem_subtype: BM_ALL_NOLOOP,
            map_subtype: MapSubtype::Empty,
            enum_flags: Vec::new(),
            len: 3,
            data: None,
        }
    }
}

/// Operator instance (`BMOperator` stand-in).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BmOperator {
    pub opname: String,
    pub slots_in: Vec<OpSlot>,
    pub slots_out: Vec<OpSlot>,
    pub finished: bool,
}
impl BmOperator {
    pub fn slot_exists_in(&self, name: &str) -> bool {
        self.slots_in.iter().any(|slot| slot.name == name)
    }
    pub fn slot_in_mut(&mut self, name: &str) -> Option<&mut OpSlot> {
        self.slots_in.iter_mut().find(|slot| slot.name == name)
    }
}

/// BMesh stand-in for the call: identity, operator support, and the
/// operator error queue (`BMO_error_*`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BMesh {
    pub id: u64,
    pub use_toolflags: bool,
    pub valid: bool,
    pub fatal_error: Option<String>,
}
impl BMesh {
    /// `bpy_bm_op_as_py_error`: a fatal operator error becomes a
    /// `RuntimeError` and is cleared.
    pub fn op_as_py_error(&mut self) -> Option<PyError> {
        self.fatal_error.take().map(|message| {
            PyError::runtime_error(format!(
                "bmesh operator: {}",
                truncate_200(&message)
            ))
        })
    }
    pub fn error_clear(&mut self) {
        self.fatal_error = None;
    }
}

/// `bpy_slot_from_py_elem_check`.
pub fn slot_from_py_elem_check(
    value: &PyValue,
    bm: u64,
    htype: u8,
    opname: &str,
    slot_name: &str,
    descr: &str,
) -> Result<BmElem, PyError> {
    let elem = match value {
        PyValue::Elem(elem) if elem.htype & htype != 0 => *elem,
        _ => {
            return Err(PyError::type_error(format!(
                "{}: keyword \"{}\" {}, expected a {} not {}",
                truncate_200(opname),
                truncate_200(slot_name),
                descr,
                string_from_htype(htype),
                truncate_200(&value.type_name()),
            )))
        }
    };
    if elem.bm.is_none() {
        return Err(PyError::type_error(format!(
            "{}: keyword \"{}\" {} invalidated element",
            truncate_200(opname),
            truncate_200(slot_name),
            descr,
        )));
    }
    if elem.bm != Some(bm) {
        return Err(PyError::type_error(format!(
            "{}: keyword \"{}\" {} from another mesh",
            truncate_200(opname),
            truncate_200(slot_name),
            descr,
        )));
    }
    Ok(elem)
}

/// `bpy_slot_from_py_elemseq_check`.
pub fn slot_from_py_elemseq_check(
    seq: &BmElemSeq,
    bm: u64,
    htype_bmo: u8,
    opname: &str,
    slot_name: &str,
    descr: &str,
) -> Result<(), PyError> {
    if seq.bm.is_none() || seq.bm != Some(bm) {
        return Err(PyError::type_error(format!(
            "{}: keyword \"{}\" {}, invalidated sequence",
            truncate_200(opname),
            truncate_200(slot_name),
            descr,
        )));
    }
    if seq.htype & htype_bmo == 0 {
        return Err(PyError::type_error(format!(
            "{}: keyword \"{}\" {}, expected a sequence of {} not {}",
            truncate_200(opname),
            truncate_200(slot_name),
            descr,
            string_from_htype(htype_bmo),
            string_from_htype(seq.htype),
        )));
    }
    Ok(())
}

fn expected_error(
    opname: &str,
    slot_name: &str,
    expected: &str,
    value: &PyValue,
) -> PyError {
    PyError::type_error(format!(
        "{}: keyword \"{}\" expected {}, not {}",
        truncate_200(opname),
        truncate_200(slot_name),
        expected,
        truncate_200(&value.type_name()),
    ))
}

/// `PyC_FlagSet_ValueFromID`.
pub fn flagset_value_from_id(
    items: &[FlagItem],
    identifier: &str,
    slot_name: &str,
) -> Result<i32, PyError> {
    items
        .iter()
        .find(|item| item.identifier == identifier)
        .map(|item| item.value)
        .ok_or_else(|| {
            PyError::type_error(format!(
                "{}: '{}' not found in ({})",
                truncate_200(slot_name),
                truncate_200(identifier),
                items
                    .iter()
                    .map(|item| format!("'{}'", item.identifier))
                    .collect::<Vec<_>>()
                    .join(", "),
            ))
        })
}

/// `PyC_FlagSet_ToBitfield`: a set of identifier strings.
pub fn flagset_to_bitfield(
    items: &[FlagItem],
    value: &PyValue,
    slot_name: &str,
) -> Result<i32, PyError> {
    let members = match value {
        PyValue::Set(members) => members,
        _ => {
            return Err(PyError::type_error(format!(
                "{}: expected a set, not {}",
                truncate_200(slot_name),
                truncate_200(&value.type_name()),
            )))
        }
    };
    let mut flag = 0i32;
    for member in members {
        match member {
            PyValue::Str(identifier) => {
                flag |= flagset_value_from_id(items, identifier, slot_name)?;
            }
            _ => {
                return Err(PyError::type_error(format!(
                    "{}: expected a string, not {}",
                    truncate_200(slot_name),
                    truncate_200(&member.type_name()),
                )))
            }
        }
    }
    Ok(flag)
}

/// `bpy_slot_from_py`: convert one keyword value into an input slot.
pub fn slot_from_py(
    bm: u64,
    slot: &mut OpSlot,
    value: &PyValue,
    opname: &str,
    slot_name: &str,
) -> Result<(), PyError> {
    match slot.slot_type {
        SlotType::Bool => {
            let param = value
                .as_bool_strict()
                .ok_or_else(|| expected_error(opname, slot_name, "True/False or 0/1", value))?;
            slot.data = Some(SlotData::Bool(param));
        }
        SlotType::Int => {
            let param = match slot.int_subtype {
                IntSubtype::Enum => {
                    let identifier = match value {
                        PyValue::Str(s) => s.as_str(),
                        _ => {
                            return Err(expected_error(
                                opname, slot_name, "a string", value,
                            ))
                        }
                    };
                    flagset_value_from_id(&slot.enum_flags, identifier, slot_name)?
                }
                IntSubtype::Flag => flagset_to_bitfield(&slot.enum_flags, value, slot_name)?,
                IntSubtype::Plain => value
                    .as_i32()
                    .ok_or_else(|| expected_error(opname, slot_name, "an int", value))?,
            };
            slot.data = Some(SlotData::Int(param));
        }
        SlotType::Float => {
            let param = value
                .as_f64()
                .ok_or_else(|| expected_error(opname, slot_name, "a float", value))?;
            slot.data = Some(SlotData::Float(param as f32));
        }
        SlotType::Mat => {
            let (values, rows, cols) = match value {
                PyValue::Matrix { values, rows, cols } => (values.clone(), *rows, *cols),
                _ => {
                    return Err(PyError::type_error(format!(
                        "{}: keyword \"{}\" expected a matrix",
                        truncate_200(opname),
                        truncate_200(slot_name),
                    )))
                }
            };
            if rows != cols || (cols != 3 && cols != 4) {
                return Err(PyError::type_error(format!(
                    "{}: keyword \"{}\" expected a 3x3 or 4x4 matrix",
                    truncate_200(opname),
                    truncate_200(slot_name),
                )));
            }
            slot.data = Some(SlotData::Matrix { values, size: cols });
        }
        SlotType::Vec => {
            let values = match value {
                PyValue::Vector(values) => values.clone(),
                PyValue::List(items) => {
                    let mut out = Vec::new();
                    for item in items {
                        out.push(item.as_f64().ok_or_else(|| {
                            expected_error(opname, slot_name, "a vector of floats", value)
                        })?);
                    }
                    out
                }
                _ => {
                    return Err(expected_error(
                        opname, slot_name, "a vector of floats", value,
                    ))
                }
            };
            if values.len() != 3 {
                return Err(PyError::type_error(format!(
                    "{}: expected 3 values, got {}",
                    truncate_200(slot_name),
                    values.len()
                )));
            }
            slot.data = Some(SlotData::Vector([
                values[0] as f32,
                values[1] as f32,
                values[2] as f32,
            ]));
        }
        SlotType::ElementBuf => {
            let htype = slot.elem_subtype & BM_ALL_NOLOOP;
            if slot.elem_subtype & ELEM_IS_SINGLE != 0 {
                let elem =
                    slot_from_py_elem_check(value, bm, htype, opname, slot_name, "single element")?;
                slot.data = Some(SlotData::ElementBuf(vec![elem]));
            } else {
                let elems = match value {
                    PyValue::ElemSeq(seq) => {
                        slot_from_py_elemseq_check(
                            seq, bm, htype, opname, slot_name, "element buffer",
                        )?;
                        seq.elems.clone()
                    }
                    PyValue::List(items) => {
                        // Plain sequence: unique elements of this mesh.
                        let mut out: Vec<BmElem> = Vec::new();
                        for item in items {
                            let elem = slot_from_py_elem_check(
                                item, bm, htype, opname, slot_name, "element buffer",
                            )?;
                            if out.contains(&elem) {
                                return Err(PyError::type_error(format!(
                                    "{}: keyword \"{}\" duplicate element",
                                    truncate_200(opname),
                                    truncate_200(slot_name),
                                )));
                            }
                            out.push(elem);
                        }
                        out
                    }
                    _ => {
                        return Err(PyError::type_error(format!(
                            "{}: keyword \"{}\" expected a bmesh sequence, list, (htype, flag) pair, not {}",
                            truncate_200(opname),
                            truncate_200(slot_name),
                            truncate_200(&value.type_name()),
                        )))
                    }
                };
                slot.data = Some(SlotData::ElementBuf(elems));
            }
        }
        SlotType::Mapping => {
            slot.data = Some(mapping_from_py(bm, slot, value, opname, slot_name)?);
        }
        SlotType::Ptr => {
            return Err(PyError::not_implemented(format!(
                "{}: keyword \"{}\" type {} not working yet!",
                truncate_200(opname),
                truncate_200(slot_name),
                slot.slot_type as i32,
            )));
        }
    }
    Ok(())
}

fn mapping_from_py(
    bm: u64,
    slot: &OpSlot,
    value: &PyValue,
    opname: &str,
    slot_name: &str,
) -> Result<SlotData, PyError> {
    // Container type check first, as upstream.
    if slot.map_subtype != MapSubtype::Empty {
        if !matches!(value, PyValue::Dict(_)) {
            return Err(expected_error(opname, slot_name, "a dict", value));
        }
    } else if !matches!(value, PyValue::Set(_)) {
        return Err(expected_error(opname, slot_name, "a set", value));
    }
    let key_check = |key: &PyValue, descr: &str| {
        slot_from_py_elem_check(key, bm, BM_ALL_NOLOOP, opname, slot_name, descr)
    };
    match slot.map_subtype {
        MapSubtype::Elem => {
            let mut map = BTreeMap::new();
            if let PyValue::Dict(pairs) = value {
                for (key, val) in pairs {
                    let key = key_check(key, "invalid key in dict")?;
                    let val = slot_from_py_elem_check(
                        val, bm, BM_ALL_NOLOOP, opname, slot_name, "invalid value in dict",
                    )?;
                    map.insert(key, val);
                }
            }
            Ok(SlotData::MapElem(map))
        }
        MapSubtype::Float => {
            let mut map = BTreeMap::new();
            if let PyValue::Dict(pairs) = value {
                for (key, val) in pairs {
                    let key = key_check(key, "invalid key in dict")?;
                    let val = val.as_f64().ok_or_else(|| {
                        expected_error(opname, slot_name, "a dict with float values", val)
                    })?;
                    map.insert(key, val as f32);
                }
            }
            Ok(SlotData::MapFloat(map))
        }
        MapSubtype::Int => {
            let mut map = BTreeMap::new();
            if let PyValue::Dict(pairs) = value {
                for (key, val) in pairs {
                    let key = key_check(key, "invalid key in dict")?;
                    let val = val.as_i32().ok_or_else(|| {
                        expected_error(opname, slot_name, "a dict with int values", val)
                    })?;
                    map.insert(key, val);
                }
            }
            Ok(SlotData::MapInt(map))
        }
        MapSubtype::Bool => {
            let mut map = BTreeMap::new();
            if let PyValue::Dict(pairs) = value {
                for (key, val) in pairs {
                    let key = key_check(key, "invalid key in dict")?;
                    let val = val.as_i32().ok_or_else(|| {
                        expected_error(opname, slot_name, "a dict with bool values", val)
                    })?;
                    map.insert(key, val != 0);
                }
            }
            Ok(SlotData::MapBool(map))
        }
        MapSubtype::Empty => {
            let mut elems = Vec::new();
            if let PyValue::Set(members) = value {
                for member in members {
                    elems.push(key_check(member, "invalid key in set")?);
                }
            }
            Ok(SlotData::MapEmpty(elems))
        }
        MapSubtype::Internal => Err(PyError::not_implemented(format!(
            "This arguments mapping subtype {} is not supported",
            slot.map_subtype.code()
        ))),
    }
}

/// `bpy_slot_to_py`: convert an executed operator's output slot.
/// Never fails upstream; unset/pointer/internal slots become `None`.
pub fn slot_to_py(slot: &OpSlot) -> PyValue {
    match (&slot.slot_type, &slot.data) {
        (SlotType::Bool, Some(SlotData::Bool(v))) => PyValue::Bool(*v),
        (SlotType::Int, Some(SlotData::Int(v))) => PyValue::Int(i64::from(*v)),
        (SlotType::Float, Some(SlotData::Float(v))) => PyValue::Float(f64::from(*v)),
        (SlotType::Mat, Some(SlotData::Matrix { values, size })) => PyValue::Matrix {
            values: values.clone(),
            rows: *size,
            cols: *size,
        },
        (SlotType::Mat, _) => PyValue::Matrix { values: vec![0.0; 16], rows: 4, cols: 4 },
        (SlotType::Vec, Some(SlotData::Vector(v))) => {
            PyValue::Vector(v.iter().take(slot.len.min(3)).map(|x| f64::from(*x)).collect())
        }
        (SlotType::Ptr, _) => PyValue::None,
        (SlotType::ElementBuf, Some(SlotData::ElementBuf(elems))) => {
            if slot.elem_subtype & ELEM_IS_SINGLE != 0 {
                elems.first().map(|e| PyValue::Elem(*e)).unwrap_or(PyValue::None)
            } else {
                PyValue::List(elems.iter().map(|e| PyValue::Elem(*e)).collect())
            }
        }
        (SlotType::Mapping, Some(SlotData::MapElem(map))) => PyValue::Dict(
            map.iter()
                .map(|(k, v)| (PyValue::Elem(*k), PyValue::Elem(*v)))
                .collect(),
        ),
        (SlotType::Mapping, Some(SlotData::MapFloat(map))) => PyValue::Dict(
            map.iter()
                .map(|(k, v)| (PyValue::Elem(*k), PyValue::Float(f64::from(*v))))
                .collect(),
        ),
        (SlotType::Mapping, Some(SlotData::MapInt(map))) => PyValue::Dict(
            map.iter()
                .map(|(k, v)| (PyValue::Elem(*k), PyValue::Int(i64::from(*v))))
                .collect(),
        ),
        (SlotType::Mapping, Some(SlotData::MapBool(map))) => PyValue::Dict(
            map.iter()
                .map(|(k, v)| (PyValue::Elem(*k), PyValue::Bool(*v)))
                .collect(),
        ),
        (SlotType::Mapping, Some(SlotData::MapEmpty(elems))) => {
            PyValue::Set(elems.iter().map(|e| PyValue::Elem(*e)).collect())
        }
        (SlotType::Mapping, Some(SlotData::MapInternal)) => PyValue::None,
        // Unset slots convert to their zero value / empty container.
        (SlotType::Bool, _) => PyValue::Bool(false),
        (SlotType::Int, _) => PyValue::Int(0),
        (SlotType::Float, _) => PyValue::Float(0.0),
        (SlotType::Vec, _) => PyValue::Vector(vec![0.0; slot.len.min(3)]),
        (SlotType::ElementBuf, _) => {
            if slot.elem_subtype & ELEM_IS_SINGLE != 0 {
                PyValue::None
            } else {
                PyValue::List(Vec::new())
            }
        }
        (SlotType::Mapping, _) => {
            if slot.map_subtype == MapSubtype::Empty {
                PyValue::Set(Vec::new())
            } else if slot.map_subtype == MapSubtype::Internal {
                PyValue::None
            } else {
                PyValue::Dict(Vec::new())
            }
        }
    }
}

/// Strip the `.out` suffix from an output slot name.
pub fn strip_out_suffix(name: &str) -> &str {
    match name.find('.') {
        Some(index) => &name[..index],
        None => name,
    }
}

/// `BPy_BMO_call`: validate the single positional BMesh argument,
/// convert keywords into input slots, execute (via the supplied
/// stand-in executor, `BMO_op_exec` upstream), then build the result
/// dict — or `None` when the operator has no output slots.
/// `BMO_op_finish` runs on every path after init.
pub fn bmo_call(
    opname: &str,
    positional: &[PyValue],
    kwargs: &[(String, PyValue)],
    bm: &mut BMesh,
    mut operator: BmOperator,
    execute: impl FnOnce(&mut BMesh, &mut BmOperator),
) -> Result<PyValue, PyError> {
    // Positional argument: exactly one BMesh.
    let positional_ok = positional.len() == 1
        && matches!(&positional[0], PyValue::Other(name) if name == "BMesh");
    if !positional_ok {
        return Err(PyError::type_error(
            "bmesh operators expect a single BMesh positional argument, all other args must be keywords"
                .to_string(),
        ));
    }
    if !bm.valid {
        return Err(PyError::value_error("BMesh is invalid".to_string()));
    }
    if !bm.use_toolflags {
        return Err(PyError::value_error(
            "bmesh created with 'use_operators=False'".to_string(),
        ));
    }
    bm.error_clear();
    operator.opname = opname.to_string();

    let result = (|| {
        for (slot_name, value) in kwargs {
            if !operator.slot_exists_in(slot_name) {
                return Err(PyError::type_error(format!(
                    "{}: keyword \"{}\" is invalid for this operator",
                    truncate_200(opname),
                    truncate_200(slot_name),
                )));
            }
            let slot = operator.slot_in_mut(slot_name).expect("checked above");
            slot_from_py(bm.id, slot, value, opname, slot_name)?;
        }
        execute(bm, &mut operator);
        if let Some(error) = bm.op_as_py_error() {
            return Err(error);
        }
        if operator.slots_out.is_empty() {
            return Ok(PyValue::None);
        }
        let mut dict: Vec<(PyValue, PyValue)> = Vec::new();
        for slot in &operator.slots_out {
            dict.push((
                PyValue::Str(strip_out_suffix(&slot.name).to_string()),
                slot_to_py(slot),
            ));
        }
        Ok(PyValue::Dict(dict))
    })();
    operator.finished = true; // BMO_op_finish
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    fn vert(bm: Option<u64>, id: u64) -> PyValue {
        PyValue::Elem(BmElem { bm, htype: BM_VERT, id })
    }
    #[test]
    fn elem_check_errors() {
        let err = slot_from_py_elem_check(&vert(Some(2), 1), 1, BM_VERT, "op", "verts", "single element")
            .unwrap_err();
        assert!(err.message.contains("from another mesh"));
        let err = slot_from_py_elem_check(&vert(None, 1), 1, BM_VERT, "op", "verts", "single element")
            .unwrap_err();
        assert!(err.message.contains("invalidated element"));
        let face = PyValue::Elem(BmElem { bm: Some(1), htype: BM_FACE, id: 3 });
        let err = slot_from_py_elem_check(&face, 1, BM_VERT, "op", "verts", "single element")
            .unwrap_err();
        assert!(err.message.contains("expected a (BMVert) not BMFace"));
    }
    #[test]
    fn scalar_slot_conversions() {
        let mut slot = OpSlot::new("use_xxx", SlotType::Bool);
        slot_from_py(1, &mut slot, &PyValue::Int(1), "op", "use_xxx").unwrap();
        assert_eq!(slot.data, Some(SlotData::Bool(true)));
        assert!(slot_from_py(1, &mut slot, &PyValue::Int(2), "op", "use_xxx").is_err());

        let mut slot = OpSlot::new("mode", SlotType::Int);
        slot.int_subtype = IntSubtype::Enum;
        slot.enum_flags = vec![FlagItem { identifier: "VERTS".into(), value: 3 }];
        slot_from_py(1, &mut slot, &PyValue::Str("VERTS".into()), "op", "mode").unwrap();
        assert_eq!(slot.data, Some(SlotData::Int(3)));
        assert!(slot_from_py(1, &mut slot, &PyValue::Int(3), "op", "mode").is_err());

        let mut slot = OpSlot::new("flags", SlotType::Int);
        slot.int_subtype = IntSubtype::Flag;
        slot.enum_flags = vec![
            FlagItem { identifier: "A".into(), value: 1 },
            FlagItem { identifier: "B".into(), value: 2 },
        ];
        let set = PyValue::Set(vec![PyValue::Str("A".into()), PyValue::Str("B".into())]);
        slot_from_py(1, &mut slot, &set, "op", "flags").unwrap();
        assert_eq!(slot.data, Some(SlotData::Int(3)));

        let mut slot = OpSlot::new("matrix", SlotType::Mat);
        let bad = PyValue::Matrix { values: vec![0.0; 4], rows: 2, cols: 2 };
        let err = slot_from_py(1, &mut slot, &bad, "op", "matrix").unwrap_err();
        assert!(err.message.contains("3x3 or 4x4"));
    }
    #[test]
    fn element_buf_and_mapping() {
        let mut slot = OpSlot::new("verts", SlotType::ElementBuf);
        slot.elem_subtype = BM_VERT;
        let list = PyValue::List(vec![vert(Some(1), 1), vert(Some(1), 2)]);
        slot_from_py(1, &mut slot, &list, "op", "verts").unwrap();
        assert_eq!(slot_to_py(&slot), list);
        let dup = PyValue::List(vec![vert(Some(1), 1), vert(Some(1), 1)]);
        assert!(slot_from_py(1, &mut slot, &dup, "op", "verts").is_err());

        let mut slot = OpSlot::new("vert_map", SlotType::Mapping);
        slot.map_subtype = MapSubtype::Float;
        let dict = PyValue::Dict(vec![(vert(Some(1), 1), PyValue::Float(0.5))]);
        slot_from_py(1, &mut slot, &dict, "op", "vert_map").unwrap();
        assert_eq!(slot_to_py(&slot), dict);
        assert!(slot_from_py(1, &mut slot, &PyValue::Set(vec![]), "op", "vert_map").is_err());

        let mut slot = OpSlot::new("internal", SlotType::Mapping);
        slot.map_subtype = MapSubtype::Internal;
        let err = slot_from_py(1, &mut slot, &PyValue::Dict(vec![]), "op", "internal").unwrap_err();
        assert_eq!(err.kind, "NotImplementedError");
    }
    #[test]
    fn full_call_round_trip() {
        let mut bm = BMesh { id: 1, use_toolflags: true, valid: true, fatal_error: None };
        let mut operator = BmOperator::default();
        operator.slots_in.push(OpSlot::new("size", SlotType::Float));
        let mut out = OpSlot::new("verts.out", SlotType::ElementBuf);
        out.elem_subtype = BM_VERT;
        operator.slots_out.push(out);
        let result = bmo_call(
            "create_cube",
            &[PyValue::Other("BMesh".into())],
            &[("size".to_string(), PyValue::Float(2.0))],
            &mut bm,
            operator,
            |_bm, op| {
                assert_eq!(op.slots_in[0].data, Some(SlotData::Float(2.0)));
                op.slots_out[0].data = Some(SlotData::ElementBuf(vec![BmElem {
                    bm: Some(1),
                    htype: BM_VERT,
                    id: 7,
                }]));
            },
        )
        .unwrap();
        assert_eq!(
            result,
            PyValue::Dict(vec![(
                PyValue::Str("verts".into()),
                PyValue::List(vec![vert(Some(1), 7)]),
            )])
        );
    }
    #[test]
    fn call_validation_and_errors() {
        let mut bm = BMesh { id: 1, use_toolflags: false, valid: true, fatal_error: None };
        let err = bmo_call(
            "op",
            &[PyValue::Other("BMesh".into())],
            &[],
            &mut bm,
            BmOperator::default(),
            |_, _| {},
        )
        .unwrap_err();
        assert_eq!(err.kind, "ValueError");
        assert!(err.message.contains("use_operators=False"));

        bm.use_toolflags = true;
        let err = bmo_call("op", &[], &[], &mut bm, BmOperator::default(), |_, _| {}).unwrap_err();
        assert!(err.message.contains("single BMesh positional"));

        let err = bmo_call(
            "op",
            &[PyValue::Other("BMesh".into())],
            &[("bogus".to_string(), PyValue::Int(1))],
            &mut bm,
            BmOperator::default(),
            |_, _| {},
        )
        .unwrap_err();
        assert!(err.message.contains("invalid for this operator"));

        // No output slots -> None; fatal error -> RuntimeError.
        let ok = bmo_call(
            "op",
            &[PyValue::Other("BMesh".into())],
            &[],
            &mut bm,
            BmOperator::default(),
            |_, _| {},
        )
        .unwrap();
        assert_eq!(ok, PyValue::None);
        let err = bmo_call(
            "op",
            &[PyValue::Other("BMesh".into())],
            &[],
            &mut bm,
            BmOperator::default(),
            |bm, _| bm.fatal_error = Some("boom".into()),
        )
        .unwrap_err();
        assert_eq!(err.kind, "RuntimeError");
        assert_eq!(err.message, "bmesh operator: boom");
        assert!(bm.fatal_error.is_none());
    }
}

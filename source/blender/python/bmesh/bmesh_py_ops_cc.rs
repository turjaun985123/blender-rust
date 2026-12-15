//! Conversion of upstream Blender file `source/blender/python/bmesh/bmesh_py_ops.cc` (commit 7d892b4e).
//! Python bridge logic over stand-ins; the CPython C-API runtime itself
//! is a named omission where noted in STATUS.

pub const ORIGINAL_PATH: &str = "source/blender/python/bmesh/bmesh_py_ops.cc";
pub const ORIGINAL_LINES: u32 = 287;
pub const STATUS: &str =
    "written-partial: CPython C-API runtime (PyTypeObject/PyType_Ready, PyModule_Create, PyObject_New, unicode/list creation); operator definition table (bmo_opdefines) from bmesh";

pub const MODULE_NAME: &str = "bmesh.ops";
pub const MODULE_DOC: &str = "Access to BMesh operators.";
pub const OP_TYPE_NAME: &str = "BMeshOpFunc";

/// Slot types (`BMO_OP_SLOT_*`) relevant to doc generation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SlotType {
    Bool,
    Int,
    Float,
    Ptr,
    Mat,
    Vec,
    ElementBuf,
    Mapping,
}

/// Int slot subtypes (`BMO_OP_SLOT_SUBTYPE_INT_*`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IntSubtype {
    Plain,
    Enum,
    Flag,
}

/// One operator slot definition (`BMOSlotType` stand-in).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SlotDef {
    pub name: String,
    pub slot_type: SlotType,
    pub int_subtype: IntSubtype,
    /// First enum identifier, used as the documented default.
    pub first_enum_id: Option<String>,
    /// Element-buffer subtype: single element vs. list.
    pub elem_is_single: bool,
}
impl SlotDef {
    pub fn new(name: &str, slot_type: SlotType) -> Self {
        Self {
            name: name.to_string(),
            slot_type,
            int_subtype: IntSubtype::Plain,
            first_enum_id: None,
            elem_is_single: false,
        }
    }
}

/// Operator definition stand-in (`BMOpDefine`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpDef {
    pub opname: String,
    pub slots_in: Vec<SlotDef>,
    pub slots_out: Vec<SlotDef>,
}

/// `bmp_slots_as_args`: render a slot list as `name=default, ...` for
/// the generated `__doc__`. Output slots have their `.out` suffix cut.
pub fn slots_as_args(slots: &[SlotDef], is_out: bool) -> String {
    let mut parts: Vec<String> = Vec::new();
    for slot in slots {
        if slot.name.is_empty() {
            break;
        }
        let name = if is_out {
            slot.name.split('.').next().unwrap_or(&slot.name)
        } else {
            &slot.name
        };
        let (value, quoted, set): (String, bool, bool) = match slot.slot_type {
            SlotType::Bool => ("False".into(), false, false),
            SlotType::Int => match slot.int_subtype {
                IntSubtype::Enum => (
                    slot.first_enum_id.clone().unwrap_or_else(|| "<Unknown>".into()),
                    true,
                    false,
                ),
                IntSubtype::Flag => (String::new(), false, true),
                IntSubtype::Plain => ("0".into(), false, false),
            },
            SlotType::Float => ("0.0".into(), false, false),
            SlotType::Ptr => ("None".into(), false, false),
            SlotType::Mat => ("Matrix()".into(), false, false),
            SlotType::Vec => ("Vector()".into(), false, false),
            SlotType::ElementBuf => (
                if slot.elem_is_single { "None" } else { "[]" }.into(),
                false,
                false,
            ),
            SlotType::Mapping => ("{}".into(), false, false),
        };
        parts.push(format!(
            "{name}={}{}{}{}{}",
            if set { "{" } else { "" },
            if quoted { "'" } else { "" },
            value,
            if quoted { "'" } else { "" },
            if set { "}" } else { "" },
        ));
    }
    parts.join(", ")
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

/// Callable operator object stand-in (`BPy_BMeshOpFunc`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BMeshOpFunc {
    pub opname: String,
}
impl BMeshOpFunc {
    /// `bpy_bmesh_op_repr`.
    pub fn repr(&self) -> String {
        format!(
            "<{} bmesh.ops.{}()>",
            truncate_200(OP_TYPE_NAME),
            truncate_200(&self.opname)
        )
    }
    /// `bpy_bmesh_op_doc_get` (`__doc__` getter).
    pub fn doc(&self, def: &OpDef) -> String {
        format!(
            "{} bmesh.ops.{}(bmesh, {})\n  -> dict({})",
            truncate_200(OP_TYPE_NAME),
            truncate_200(&self.opname),
            slots_as_args(&def.slots_in, false),
            slots_as_args(&def.slots_out, true),
        )
    }
}

/// Operator registry stand-in for `bmo_opdefines` +
/// `BMO_opcode_from_opname`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OpRegistry {
    pub defs: Vec<OpDef>,
}
impl OpRegistry {
    pub fn opcode_from_opname(&self, opname: &str) -> Option<usize> {
        self.defs.iter().position(|def| def.opname == opname)
    }
    /// `bpy_bmesh_ops_module_getattro`: lazily create the callable for
    /// a known operator, else `AttributeError`.
    pub fn module_getattro(&self, name: &str) -> Result<BMeshOpFunc, String> {
        match self.opcode_from_opname(name) {
            // Use the static (registry) name, as upstream does, since
            // the requested name may be freed after the call.
            Some(opcode) => Ok(BMeshOpFunc { opname: self.defs[opcode].opname.clone() }),
            None => Err(format!(
                "BMeshOpsModule: operator \"{}\" doesn't exist",
                truncate_200(name)
            )),
        }
    }
    /// `bpy_bmesh_ops_module_dir`: every operator name, in table order.
    pub fn module_dir(&self) -> Vec<String> {
        self.defs.iter().map(|def| def.opname.clone()).collect()
    }
    pub fn total(&self) -> usize {
        self.defs.len()
    }
}

/// Type object description (`bmesh_op_Type`): the slots upstream sets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OpTypeSpec {
    pub tp_name: &'static str,
    pub has_repr: bool,
    pub has_call: bool,
    pub getset: &'static [&'static str],
    pub flags_default: bool,
}
pub const OP_TYPE_SPEC: OpTypeSpec = OpTypeSpec {
    tp_name: OP_TYPE_NAME,
    has_repr: true,
    has_call: true, // BPy_BMO_call
    getset: &["__doc__"],
    flags_default: true,
};

/// Module method table.
pub const METHODS: &[&str] = &["__getattr__", "__dir__"];

/// Stand-in result of `BPyInit_bmesh_ops`; `None` when type
/// initialisation (`PyType_Ready`) fails upstream.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpsModule {
    pub name: &'static str,
    pub doc: &'static str,
    pub methods: Vec<&'static str>,
}
pub fn init_bmesh_ops(type_ready_ok: bool) -> Option<OpsModule> {
    if !type_ready_ok {
        return None;
    }
    Some(OpsModule {
        name: MODULE_NAME,
        doc: MODULE_DOC,
        methods: METHODS.to_vec(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sample_registry() -> OpRegistry {
        let mut enum_slot = SlotDef::new("mode", SlotType::Int);
        enum_slot.int_subtype = IntSubtype::Enum;
        enum_slot.first_enum_id = Some("VERTS".into());
        let mut flag_slot = SlotDef::new("use_flags", SlotType::Int);
        flag_slot.int_subtype = IntSubtype::Flag;
        let mut single = SlotDef::new("vert", SlotType::ElementBuf);
        single.elem_is_single = true;
        OpRegistry {
            defs: vec![OpDef {
                opname: "create_cube".into(),
                slots_in: vec![
                    SlotDef::new("size", SlotType::Float),
                    SlotDef::new("matrix", SlotType::Mat),
                    enum_slot,
                    flag_slot,
                    single,
                    SlotDef::new("verts", SlotType::ElementBuf),
                    SlotDef::new("calc_uvs", SlotType::Bool),
                ],
                slots_out: vec![SlotDef::new("verts.out", SlotType::ElementBuf)],
            }],
        }
    }
    #[test]
    fn slots_as_args_defaults() {
        let registry = sample_registry();
        let def = &registry.defs[0];
        assert_eq!(
            slots_as_args(&def.slots_in, false),
            "size=0.0, matrix=Matrix(), mode='VERTS', use_flags={}, vert=None, verts=[], calc_uvs=False"
        );
        assert_eq!(slots_as_args(&def.slots_out, true), "verts=[]");
    }
    #[test]
    fn getattro_dir_and_doc() {
        let registry = sample_registry();
        let op = registry.module_getattro("create_cube").unwrap();
        assert_eq!(op.repr(), "<BMeshOpFunc bmesh.ops.create_cube()>");
        assert!(op.doc(&registry.defs[0]).contains("-> dict(verts=[])"));
        assert_eq!(registry.module_dir(), vec!["create_cube"]);
        let err = registry.module_getattro("nope").unwrap_err();
        assert!(err.contains("doesn't exist"));
    }
    #[test]
    fn init_failure() {
        assert!(init_bmesh_ops(false).is_none());
        assert_eq!(init_bmesh_ops(true).unwrap().name, "bmesh.ops");
    }
}

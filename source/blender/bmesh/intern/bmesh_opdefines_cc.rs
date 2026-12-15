// Rust port of upstream Blender file `source/blender/bmesh/intern/bmesh_opdefines.cc`.
// Upstream commit: 7d892b4e. Status: written-partial (written, unverified; no build run).
// Definitions of all BMesh operators: name, input/output slots with
// types/subtypes/enum values, init/exec callback names, and type
// flags, in upstream table order. Operator and slot names must not be
// renamed (callers reference them by string). Geometry slot naming
// follows upstream convention (`verts`/`edges`/`faces`/`geom` in,
// `*.out` out).
// Omission: the per-operator documentation comments (parsed upstream
// for Python docs) are not reproduced; `bmo_convex_hull_def` is in the
// table unconditionally here (upstream gates it on WITH_BULLET).
// Original behaviour reimplemented idiomatically; no copied upstream code.

/// Path of the original file in the upstream Blender repository.
pub const ORIGINAL_PATH: &str = "source/blender/bmesh/intern/bmesh_opdefines.cc";
/// Line count of the original file at the scaffolded upstream commit.
pub const ORIGINAL_LINES: u32 = 3188;
/// Conversion status of this file.
pub const STATUS: &str = "written-partial";

// Slot type system (self-contained copy of the operator API header port).
pub const BM_VERT: u8 = 1;
pub const BM_EDGE: u8 = 2;
pub const BM_FACE: u8 = 8;
pub mod elem_subtype {
    pub const VERT: i32 = 1;
    pub const EDGE: i32 = 2;
    pub const FACE: i32 = 8;
    pub const IS_SINGLE: i32 = 16;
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
/// Upstream `eBMOpSlotSubType_Map` / `eBMOpSlotSubType_Int` values
/// (`bmesh_operator_api.hh`); `i32` matches `BmOpSlotSubType::Elem`'s payload
/// and the `#[repr(i32)]` subtype enums below, whose discriminants use them.
pub const BMO_OP_SLOT_SUBTYPE_MAP_ELEM: i32 = 65;
pub const BMO_OP_SLOT_SUBTYPE_MAP_FLT: i32 = 66;
pub const BMO_OP_SLOT_SUBTYPE_INT_ENUM: i32 = 200;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum BmOpSlotSubTypeMap {
    Empty = 64,
    Elem = BMO_OP_SLOT_SUBTYPE_MAP_ELEM,
    Flt = BMO_OP_SLOT_SUBTYPE_MAP_FLT,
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
    Enum = BMO_OP_SLOT_SUBTYPE_INT_ENUM,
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
    pub fn contains(self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }
}
impl std::ops::BitOr for BmOpTypeFlag {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self {
        Self(self.0 | rhs.0)
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BmoSlotType {
    pub name: &'static str,
    pub slot_type: BmOpSlotType,
    pub subtype: BmOpSlotSubType,
    pub enum_flags: &'static [BmoFlagSet],
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BmOpDefine {
    pub opname: &'static str,
    pub slot_types_in: &'static [BmoSlotType],
    pub slot_types_out: &'static [BmoSlotType],
    pub init: Option<&'static str>,
    pub exec: &'static str,
    pub type_flag: BmOpTypeFlag,
}

/// Shared enum/flag value sets referenced by int slots.
pub mod flagsets {
    use super::BmoFlagSet;

    pub const BMO_ENUM_AXIS_XYZ: &[BmoFlagSet] = &[
        BmoFlagSet { value: 0, identifier: "X" },
        BmoFlagSet { value: 1, identifier: "Y" },
        BmoFlagSet { value: 2, identifier: "Z" },
    ];
    pub const BMO_ENUM_AXIS_NEG_XYZ_AND_XYZ: &[BmoFlagSet] = &[
        BmoFlagSet { value: 0, identifier: "-X" },
        BmoFlagSet { value: 1, identifier: "-Y" },
        BmoFlagSet { value: 2, identifier: "-Z" },
        BmoFlagSet { value: 3, identifier: "X" },
        BmoFlagSet { value: 4, identifier: "Y" },
        BmoFlagSet { value: 5, identifier: "Z" },
    ];
    pub const BMO_ENUM_FALLOFF_TYPE: &[BmoFlagSet] = &[
        BmoFlagSet { value: 0, identifier: "SMOOTH" },
        BmoFlagSet { value: 1, identifier: "SPHERE" },
        BmoFlagSet { value: 2, identifier: "ROOT" },
        BmoFlagSet { value: 3, identifier: "SHARP" },
        BmoFlagSet { value: 4, identifier: "LINEAR" },
        BmoFlagSet { value: 7, identifier: "INVERSE_SQUARE" },
    ];
    pub const BMO_ENUM_RELAX_EDGE_LOOPS_INTERPOLATION_METHOD: &[BmoFlagSet] = &[
        BmoFlagSet { value: 0, identifier: "CUBIC" },
        BmoFlagSet { value: 1, identifier: "LINEAR" },
    ];
    pub const BMO_ENUM_CURVE_RESTRICTION: &[BmoFlagSet] = &[
        BmoFlagSet { value: 0, identifier: "NONE" },
        BmoFlagSet { value: 1, identifier: "RAISE" },
        BmoFlagSet { value: 2, identifier: "LOWER" },
    ];
    pub const BMO_ENUM_CURVE_INTERPOLATION_METHOD: &[BmoFlagSet] = &[
        BmoFlagSet { value: 0, identifier: "CUBIC" },
        BmoFlagSet { value: 1, identifier: "LINEAR" },
    ];
    pub const BMO_ENUM_FIT_EDGE_LOOPS_TO_ANNOTATION_METHOD: &[BmoFlagSet] = &[
        BmoFlagSet { value: 0, identifier: "SPREAD" },
        BmoFlagSet { value: 1, identifier: "SPREAD_EVENLY" },
        BmoFlagSet { value: 2, identifier: "PROJECT" },
    ];
    pub const BMO_ENUM_DISSOLVE_LIMIT_FLAGS: &[BmoFlagSet] = &[
        BmoFlagSet { value: 1, identifier: "NORMAL" },
        BmoFlagSet { value: 2, identifier: "MATERIAL" },
        BmoFlagSet { value: 4, identifier: "SEAM" },
        BmoFlagSet { value: 8, identifier: "SHARP" },
        BmoFlagSet { value: 16, identifier: "UV" },
    ];
    pub const BMO_ENUM_TRIANGULATE_QUAD_METHOD: &[BmoFlagSet] = &[
        BmoFlagSet { value: 0, identifier: "BEAUTY" },
        BmoFlagSet { value: 1, identifier: "FIXED" },
        BmoFlagSet { value: 2, identifier: "ALTERNATE" },
        BmoFlagSet { value: 3, identifier: "SHORT_EDGE" },
        BmoFlagSet { value: 4, identifier: "LONG_EDGE" },
    ];
    pub const BMO_ENUM_TRIANGULATE_NGON_METHOD: &[BmoFlagSet] = &[
        BmoFlagSet { value: 0, identifier: "BEAUTY" },
        BmoFlagSet { value: 1, identifier: "EAR_CLIP" },
    ];
    pub const BMO_ENUM_SUBDIVIDE_EDGES_QUAD_CORNER_TYPE: &[BmoFlagSet] = &[
        BmoFlagSet { value: 3, identifier: "STRAIGHT_CUT" },
        BmoFlagSet { value: 0, identifier: "INNER_VERT" },
        BmoFlagSet { value: 1, identifier: "PATH" },
        BmoFlagSet { value: 2, identifier: "FAN" },
    ];
    pub const BMO_ENUM_SUBDIVIDE_EDGERING_INTERP_MODE: &[BmoFlagSet] = &[
        BmoFlagSet { value: 0, identifier: "LINEAR" },
        BmoFlagSet { value: 1, identifier: "PATH" },
        BmoFlagSet { value: 2, identifier: "SURFACE" },
    ];
    pub const BMO_ENUM_DELETE_CONTEXT: &[BmoFlagSet] = &[
        BmoFlagSet { value: 1, identifier: "VERTS" },
        BmoFlagSet { value: 2, identifier: "EDGES" },
        BmoFlagSet { value: 3, identifier: "FACES_ONLY" },
        BmoFlagSet { value: 4, identifier: "EDGES_FACES" },
        BmoFlagSet { value: 5, identifier: "FACES" },
        BmoFlagSet { value: 6, identifier: "FACES_KEEP_BOUNDARY" },
        BmoFlagSet { value: 7, identifier: "TAGGED_ONLY" },
    ];
    pub const BMO_ENUM_QUADSPHERE_METHOD: &[BmoFlagSet] = &[
        BmoFlagSet { value: 0, identifier: "EVEN_AREA" },
        BmoFlagSet { value: 1, identifier: "EVEN_ANGLE" },
    ];
    pub const BMO_ENUM_BEVEL_OFFSET_TYPE: &[BmoFlagSet] = &[
        BmoFlagSet { value: 0, identifier: "OFFSET" },
        BmoFlagSet { value: 1, identifier: "WIDTH" },
        BmoFlagSet { value: 2, identifier: "DEPTH" },
        BmoFlagSet { value: 3, identifier: "PERCENT" },
        BmoFlagSet { value: 4, identifier: "ABSOLUTE" },
    ];
    pub const BMO_ENUM_BEVEL_PROFILE_TYPE: &[BmoFlagSet] = &[
        BmoFlagSet { value: 0, identifier: "SUPERELLIPSE" },
        BmoFlagSet { value: 1, identifier: "CUSTOM" },
    ];
    pub const BMO_ENUM_BEVEL_FACE_STRENGTH_TYPE: &[BmoFlagSet] = &[
        BmoFlagSet { value: 0, identifier: "NONE" },
        BmoFlagSet { value: 1, identifier: "NEW" },
        BmoFlagSet { value: 2, identifier: "AFFECTED" },
        BmoFlagSet { value: 3, identifier: "ALL" },
    ];
    pub const BMO_ENUM_BEVEL_MITER_TYPE: &[BmoFlagSet] = &[
        BmoFlagSet { value: 0, identifier: "SHARP" },
        BmoFlagSet { value: 1, identifier: "PATCH" },
        BmoFlagSet { value: 2, identifier: "ARC" },
    ];
    pub const BMO_ENUM_BEVEL_VMESH_METHOD: &[BmoFlagSet] = &[
        BmoFlagSet { value: 0, identifier: "ADJ" },
        BmoFlagSet { value: 1, identifier: "CUTOFF" },
    ];
    pub const BMO_ENUM_BEVEL_AFFECT_TYPE: &[BmoFlagSet] = &[
        BmoFlagSet { value: 0, identifier: "VERTICES" },
        BmoFlagSet { value: 1, identifier: "EDGES" },
    ];
    pub const BMO_ENUM_BEAUTIFY_FILL_METHOD: &[BmoFlagSet] = &[
        BmoFlagSet { value: 0, identifier: "AREA" },
        BmoFlagSet { value: 1, identifier: "ANGLE" },
    ];
    pub const BMO_ENUM_POKE_CENTER_MODE: &[BmoFlagSet] = &[
        BmoFlagSet { value: 0, identifier: "MEAN_WEIGHTED" },
        BmoFlagSet { value: 1, identifier: "MEAN" },
        BmoFlagSet { value: 2, identifier: "BOUNDS" },
    ];
    pub const BMO_ENUM_SPACE_EDGE_LOOPS_EVENLY_INTERPOLATION_METHOD: &[BmoFlagSet] = &[
        BmoFlagSet { value: 0, identifier: "CUBIC" },
        BmoFlagSet { value: 1, identifier: "LINEAR" },
    ];
}

pub const BMO_AVERAGE_VERT_FACEDATA_DEF: BmOpDefine = BmOpDefine {
    opname: "average_vert_facedata",
    slot_types_in: &[
        BmoSlotType { name: "verts", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::VERT), enum_flags: &[] },
    ],
    slot_types_out: &[
    ],
    init: None,
    exec: "bmo_average_vert_facedata_exec",
    type_flag: BmOpTypeFlag(0),
};

pub const BMO_BEAUTIFY_FILL_DEF: BmOpDefine = BmOpDefine {
    opname: "beautify_fill",
    slot_types_in: &[
        BmoSlotType { name: "faces", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::FACE), enum_flags: &[] },
        BmoSlotType { name: "edges", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::EDGE), enum_flags: &[] },
        BmoSlotType { name: "use_restrict_tag", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "method", slot_type: BmOpSlotType::Int, subtype: BmOpSlotSubType::Int(BmOpSlotSubTypeInt::Enum), enum_flags: flagsets::BMO_ENUM_BEAUTIFY_FILL_METHOD },
    ],
    slot_types_out: &[
        BmoSlotType { name: "geom.out", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::VERT | elem_subtype::EDGE | elem_subtype::FACE), enum_flags: &[] },
    ],
    init: None,
    exec: "bmo_beautify_fill_exec",
    type_flag: BmOpTypeFlag(15),
};

pub const BMO_BEVEL_DEF: BmOpDefine = BmOpDefine {
    opname: "bevel",
    slot_types_in: &[
        BmoSlotType { name: "geom", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::VERT | elem_subtype::EDGE | elem_subtype::FACE), enum_flags: &[] },
        BmoSlotType { name: "offset", slot_type: BmOpSlotType::Flt, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "offset_type", slot_type: BmOpSlotType::Int, subtype: BmOpSlotSubType::Int(BmOpSlotSubTypeInt::Enum), enum_flags: flagsets::BMO_ENUM_BEVEL_OFFSET_TYPE },
        BmoSlotType { name: "profile_type", slot_type: BmOpSlotType::Int, subtype: BmOpSlotSubType::Int(BmOpSlotSubTypeInt::Enum), enum_flags: flagsets::BMO_ENUM_BEVEL_PROFILE_TYPE },
        BmoSlotType { name: "segments", slot_type: BmOpSlotType::Int, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "profile", slot_type: BmOpSlotType::Flt, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "affect", slot_type: BmOpSlotType::Int, subtype: BmOpSlotSubType::Int(BmOpSlotSubTypeInt::Enum), enum_flags: flagsets::BMO_ENUM_BEVEL_AFFECT_TYPE },
        BmoSlotType { name: "clamp_overlap", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "material", slot_type: BmOpSlotType::Int, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "loop_slide", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "mark_seam", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "mark_sharp", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "harden_normals", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "face_strength_mode", slot_type: BmOpSlotType::Int, subtype: BmOpSlotSubType::Int(BmOpSlotSubTypeInt::Enum), enum_flags: flagsets::BMO_ENUM_BEVEL_FACE_STRENGTH_TYPE },
        BmoSlotType { name: "miter_outer", slot_type: BmOpSlotType::Int, subtype: BmOpSlotSubType::Int(BmOpSlotSubTypeInt::Enum), enum_flags: flagsets::BMO_ENUM_BEVEL_MITER_TYPE },
        BmoSlotType { name: "miter_inner", slot_type: BmOpSlotType::Int, subtype: BmOpSlotSubType::Int(BmOpSlotSubTypeInt::Enum), enum_flags: flagsets::BMO_ENUM_BEVEL_MITER_TYPE },
        BmoSlotType { name: "spread", slot_type: BmOpSlotType::Flt, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "custom_profile", slot_type: BmOpSlotType::Ptr, subtype: BmOpSlotSubType::Ptr(BmOpSlotSubTypePtr::Struct), enum_flags: &[] },
        BmoSlotType { name: "vmesh_method", slot_type: BmOpSlotType::Int, subtype: BmOpSlotSubType::Int(BmOpSlotSubTypeInt::Enum), enum_flags: flagsets::BMO_ENUM_BEVEL_VMESH_METHOD },
    ],
    slot_types_out: &[
        BmoSlotType { name: "faces.out", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::FACE), enum_flags: &[] },
        BmoSlotType { name: "edges.out", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::EDGE), enum_flags: &[] },
        BmoSlotType { name: "verts.out", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::VERT), enum_flags: &[] },
    ],
    init: None,
    exec: "bmo_bevel_exec",
    type_flag: BmOpTypeFlag(15),
};

pub const BMO_BISECT_EDGES_DEF: BmOpDefine = BmOpDefine {
    opname: "bisect_edges",
    slot_types_in: &[
        BmoSlotType { name: "edges", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::EDGE), enum_flags: &[] },
        BmoSlotType { name: "cuts", slot_type: BmOpSlotType::Int, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "edge_percents", slot_type: BmOpSlotType::Mapping, subtype: BmOpSlotSubType::Map(BmOpSlotSubTypeMap::Flt), enum_flags: &[] },
    ],
    slot_types_out: &[
        BmoSlotType { name: "geom_split.out", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::VERT | elem_subtype::EDGE | elem_subtype::FACE), enum_flags: &[] },
    ],
    init: None,
    exec: "bmo_bisect_edges_exec",
    type_flag: BmOpTypeFlag(15),
};

pub const BMO_BMESH_TO_MESH_DEF: BmOpDefine = BmOpDefine {
    opname: "bmesh_to_mesh",
    slot_types_in: &[
        BmoSlotType { name: "mesh", slot_type: BmOpSlotType::Ptr, subtype: BmOpSlotSubType::Ptr(BmOpSlotSubTypePtr::Mesh), enum_flags: &[] },
        BmoSlotType { name: "object", slot_type: BmOpSlotType::Ptr, subtype: BmOpSlotSubType::Ptr(BmOpSlotSubTypePtr::Object), enum_flags: &[] },
    ],
    slot_types_out: &[
    ],
    init: None,
    exec: "bmo_bmesh_to_mesh_exec",
    type_flag: BmOpTypeFlag(0),
};

pub const BMO_BRIDGE_LOOPS_DEF: BmOpDefine = BmOpDefine {
    opname: "bridge_loops",
    slot_types_in: &[
        BmoSlotType { name: "edges", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::EDGE), enum_flags: &[] },
        BmoSlotType { name: "use_pairs", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "use_cyclic", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "use_merge", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "merge_factor", slot_type: BmOpSlotType::Flt, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "twist_offset", slot_type: BmOpSlotType::Int, subtype: BmOpSlotSubType::None, enum_flags: &[] },
    ],
    slot_types_out: &[
        BmoSlotType { name: "faces.out", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::FACE), enum_flags: &[] },
        BmoSlotType { name: "edges.out", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::EDGE), enum_flags: &[] },
    ],
    init: None,
    exec: "bmo_bridge_loops_exec",
    type_flag: BmOpTypeFlag(14),
};

pub const BMO_CIRCULARIZE_DEF: BmOpDefine = BmOpDefine {
    opname: "circularize",
    slot_types_in: &[
        BmoSlotType { name: "geom", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::VERT | elem_subtype::EDGE | elem_subtype::FACE), enum_flags: &[] },
        BmoSlotType { name: "factor", slot_type: BmOpSlotType::Flt, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "custom_radius", slot_type: BmOpSlotType::Flt, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "angle", slot_type: BmOpSlotType::Flt, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "fit_method", slot_type: BmOpSlotType::Int, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "flatten", slot_type: BmOpSlotType::Flt, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "regular", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "inner_strength", slot_type: BmOpSlotType::Flt, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "inner_falloff", slot_type: BmOpSlotType::Flt, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "lock_x", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "lock_y", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "lock_z", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "mirror_x", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "mirror_y", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "mirror_z", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
    ],
    slot_types_out: &[
    ],
    init: None,
    exec: "bmo_circularize_exec",
    type_flag: BmOpTypeFlag(2),
};

pub const BMO_FLATTEN_DEF: BmOpDefine = BmOpDefine {
    opname: "flatten",
    slot_types_in: &[
        BmoSlotType { name: "geom", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::VERT | elem_subtype::EDGE | elem_subtype::FACE), enum_flags: &[] },
        BmoSlotType { name: "factor", slot_type: BmOpSlotType::Flt, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "method", slot_type: BmOpSlotType::Int, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "view_normal", slot_type: BmOpSlotType::Vec, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "lock_x", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "lock_y", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "lock_z", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
    ],
    slot_types_out: &[
    ],
    init: None,
    exec: "bmo_flatten_exec",
    type_flag: BmOpTypeFlag(2),
};

pub const BMO_COLLAPSE_DEF: BmOpDefine = BmOpDefine {
    opname: "collapse",
    slot_types_in: &[
        BmoSlotType { name: "edges", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::EDGE), enum_flags: &[] },
        BmoSlotType { name: "uvs", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
    ],
    slot_types_out: &[
    ],
    init: None,
    exec: "bmo_collapse_exec",
    type_flag: BmOpTypeFlag(15),
};

pub const BMO_COLLAPSE_UVS_DEF: BmOpDefine = BmOpDefine {
    opname: "collapse_uvs",
    slot_types_in: &[
        BmoSlotType { name: "edges", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::EDGE), enum_flags: &[] },
    ],
    slot_types_out: &[
    ],
    init: None,
    exec: "bmo_collapse_uvs_exec",
    type_flag: BmOpTypeFlag(0),
};

pub const BMO_CONNECT_VERTS_DEF: BmOpDefine = BmOpDefine {
    opname: "connect_verts",
    slot_types_in: &[
        BmoSlotType { name: "verts", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::VERT), enum_flags: &[] },
        BmoSlotType { name: "faces_exclude", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::FACE), enum_flags: &[] },
        BmoSlotType { name: "check_degenerate", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
    ],
    slot_types_out: &[
        BmoSlotType { name: "edges.out", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::EDGE), enum_flags: &[] },
    ],
    init: None,
    exec: "bmo_connect_verts_exec",
    type_flag: BmOpTypeFlag(7),
};

pub const BMO_CONNECT_VERTS_CONCAVE_DEF: BmOpDefine = BmOpDefine {
    opname: "connect_verts_concave",
    slot_types_in: &[
        BmoSlotType { name: "faces", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::FACE), enum_flags: &[] },
    ],
    slot_types_out: &[
        BmoSlotType { name: "edges.out", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::EDGE), enum_flags: &[] },
        BmoSlotType { name: "faces.out", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::FACE), enum_flags: &[] },
    ],
    init: None,
    exec: "bmo_connect_verts_concave_exec",
    type_flag: BmOpTypeFlag(7),
};

pub const BMO_CONNECT_VERTS_NONPLANAR_DEF: BmOpDefine = BmOpDefine {
    opname: "connect_verts_nonplanar",
    slot_types_in: &[
        BmoSlotType { name: "angle_limit", slot_type: BmOpSlotType::Flt, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "faces", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::FACE), enum_flags: &[] },
    ],
    slot_types_out: &[
        BmoSlotType { name: "edges.out", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::EDGE), enum_flags: &[] },
        BmoSlotType { name: "faces.out", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::FACE), enum_flags: &[] },
    ],
    init: None,
    exec: "bmo_connect_verts_nonplanar_exec",
    type_flag: BmOpTypeFlag(7),
};

pub const BMO_CONNECT_VERT_PAIR_DEF: BmOpDefine = BmOpDefine {
    opname: "connect_vert_pair",
    slot_types_in: &[
        BmoSlotType { name: "verts", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::VERT), enum_flags: &[] },
        BmoSlotType { name: "verts_exclude", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::VERT), enum_flags: &[] },
        BmoSlotType { name: "faces_exclude", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::FACE), enum_flags: &[] },
    ],
    slot_types_out: &[
        BmoSlotType { name: "edges.out", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::EDGE), enum_flags: &[] },
    ],
    init: None,
    exec: "bmo_connect_vert_pair_exec",
    type_flag: BmOpTypeFlag(7),
};

pub const BMO_CONTEXTUAL_CREATE_DEF: BmOpDefine = BmOpDefine {
    opname: "contextual_create",
    slot_types_in: &[
        BmoSlotType { name: "geom", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::VERT | elem_subtype::EDGE | elem_subtype::FACE), enum_flags: &[] },
        BmoSlotType { name: "mat_nr", slot_type: BmOpSlotType::Int, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "use_smooth", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
    ],
    slot_types_out: &[
        BmoSlotType { name: "faces.out", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::FACE), enum_flags: &[] },
        BmoSlotType { name: "edges.out", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::EDGE), enum_flags: &[] },
    ],
    init: None,
    exec: "bmo_contextual_create_exec",
    type_flag: BmOpTypeFlag(15),
};

pub const BMO_CONVEX_HULL_DEF: BmOpDefine = BmOpDefine {
    opname: "convex_hull",
    slot_types_in: &[
        BmoSlotType { name: "input", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::VERT | elem_subtype::EDGE | elem_subtype::FACE), enum_flags: &[] },
        BmoSlotType { name: "use_existing_faces", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
    ],
    slot_types_out: &[
        BmoSlotType { name: "geom.out", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::VERT | elem_subtype::EDGE | elem_subtype::FACE), enum_flags: &[] },
        BmoSlotType { name: "geom_interior.out", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::VERT | elem_subtype::EDGE | elem_subtype::FACE), enum_flags: &[] },
        BmoSlotType { name: "geom_unused.out", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::VERT | elem_subtype::EDGE | elem_subtype::FACE), enum_flags: &[] },
        BmoSlotType { name: "geom_holes.out", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::VERT | elem_subtype::EDGE | elem_subtype::FACE), enum_flags: &[] },
    ],
    init: None,
    exec: "bmo_convex_hull_exec",
    type_flag: BmOpTypeFlag(14),
};

pub const BMO_CREATE_CIRCLE_DEF: BmOpDefine = BmOpDefine {
    opname: "create_circle",
    slot_types_in: &[
        BmoSlotType { name: "cap_ends", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "cap_tris", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "segments", slot_type: BmOpSlotType::Int, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "radius", slot_type: BmOpSlotType::Flt, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "matrix", slot_type: BmOpSlotType::Mat, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "calc_uvs", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
    ],
    slot_types_out: &[
        BmoSlotType { name: "verts.out", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::VERT), enum_flags: &[] },
    ],
    init: None,
    exec: "bmo_create_circle_exec",
    type_flag: BmOpTypeFlag(6),
};

pub const BMO_CREATE_CONE_DEF: BmOpDefine = BmOpDefine {
    opname: "create_cone",
    slot_types_in: &[
        BmoSlotType { name: "cap_ends", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "cap_tris", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "segments", slot_type: BmOpSlotType::Int, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "radius1", slot_type: BmOpSlotType::Flt, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "radius2", slot_type: BmOpSlotType::Flt, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "depth", slot_type: BmOpSlotType::Flt, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "matrix", slot_type: BmOpSlotType::Mat, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "calc_uvs", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
    ],
    slot_types_out: &[
        BmoSlotType { name: "verts.out", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::VERT), enum_flags: &[] },
    ],
    init: None,
    exec: "bmo_create_cone_exec",
    type_flag: BmOpTypeFlag(6),
};

pub const BMO_CREATE_CUBE_DEF: BmOpDefine = BmOpDefine {
    opname: "create_cube",
    slot_types_in: &[
        BmoSlotType { name: "size", slot_type: BmOpSlotType::Flt, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "matrix", slot_type: BmOpSlotType::Mat, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "calc_uvs", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
    ],
    slot_types_out: &[
        BmoSlotType { name: "verts.out", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::VERT), enum_flags: &[] },
    ],
    init: None,
    exec: "bmo_create_cube_exec",
    type_flag: BmOpTypeFlag(6),
};

pub const BMO_CREATE_GRID_DEF: BmOpDefine = BmOpDefine {
    opname: "create_grid",
    slot_types_in: &[
        BmoSlotType { name: "x_segments", slot_type: BmOpSlotType::Int, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "y_segments", slot_type: BmOpSlotType::Int, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "size", slot_type: BmOpSlotType::Flt, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "matrix", slot_type: BmOpSlotType::Mat, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "calc_uvs", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
    ],
    slot_types_out: &[
        BmoSlotType { name: "verts.out", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::VERT), enum_flags: &[] },
    ],
    init: None,
    exec: "bmo_create_grid_exec",
    type_flag: BmOpTypeFlag(6),
};

pub const BMO_CREATE_ICOSPHERE_DEF: BmOpDefine = BmOpDefine {
    opname: "create_icosphere",
    slot_types_in: &[
        BmoSlotType { name: "subdivisions", slot_type: BmOpSlotType::Int, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "radius", slot_type: BmOpSlotType::Flt, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "matrix", slot_type: BmOpSlotType::Mat, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "calc_uvs", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
    ],
    slot_types_out: &[
        BmoSlotType { name: "verts.out", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::VERT), enum_flags: &[] },
    ],
    init: None,
    exec: "bmo_create_icosphere_exec",
    type_flag: BmOpTypeFlag(6),
};

pub const BMO_CREATE_MONKEY_DEF: BmOpDefine = BmOpDefine {
    opname: "create_monkey",
    slot_types_in: &[
        BmoSlotType { name: "matrix", slot_type: BmOpSlotType::Mat, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "calc_uvs", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
    ],
    slot_types_out: &[
        BmoSlotType { name: "verts.out", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::VERT), enum_flags: &[] },
    ],
    init: None,
    exec: "bmo_create_monkey_exec",
    type_flag: BmOpTypeFlag(6),
};

pub const BMO_CREATE_QUADSPHERE_DEF: BmOpDefine = BmOpDefine {
    opname: "create_quadsphere",
    slot_types_in: &[
        BmoSlotType { name: "segments", slot_type: BmOpSlotType::Int, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "method", slot_type: BmOpSlotType::Int, subtype: BmOpSlotSubType::Int(BmOpSlotSubTypeInt::Enum), enum_flags: flagsets::BMO_ENUM_QUADSPHERE_METHOD },
        BmoSlotType { name: "radius", slot_type: BmOpSlotType::Flt, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "matrix", slot_type: BmOpSlotType::Mat, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "calc_uvs", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
    ],
    slot_types_out: &[
        BmoSlotType { name: "verts.out", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::VERT), enum_flags: &[] },
    ],
    init: None,
    exec: "bmo_create_quadsphere_exec",
    type_flag: BmOpTypeFlag(6),
};

pub const BMO_CREATE_UVSPHERE_DEF: BmOpDefine = BmOpDefine {
    opname: "create_uvsphere",
    slot_types_in: &[
        BmoSlotType { name: "u_segments", slot_type: BmOpSlotType::Int, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "v_segments", slot_type: BmOpSlotType::Int, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "radius", slot_type: BmOpSlotType::Flt, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "matrix", slot_type: BmOpSlotType::Mat, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "calc_uvs", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
    ],
    slot_types_out: &[
        BmoSlotType { name: "verts.out", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::VERT), enum_flags: &[] },
    ],
    init: None,
    exec: "bmo_create_uvsphere_exec",
    type_flag: BmOpTypeFlag(6),
};

pub const BMO_CREATE_VERT_DEF: BmOpDefine = BmOpDefine {
    opname: "create_vert",
    slot_types_in: &[
        BmoSlotType { name: "co", slot_type: BmOpSlotType::Vec, subtype: BmOpSlotSubType::None, enum_flags: &[] },
    ],
    slot_types_out: &[
        BmoSlotType { name: "vert.out", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::VERT), enum_flags: &[] },
    ],
    init: None,
    exec: "bmo_create_vert_exec",
    type_flag: BmOpTypeFlag(0),
};

pub const BMO_CURVE_EDGE_LOOPS_BETWEEN_SELECTED_DEF: BmOpDefine = BmOpDefine {
    opname: "curve_edge_loops_between_selected",
    slot_types_in: &[
        BmoSlotType { name: "geom", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::VERT | elem_subtype::EDGE | elem_subtype::FACE), enum_flags: &[] },
        BmoSlotType { name: "factor", slot_type: BmOpSlotType::Flt, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "clamp_elevation", slot_type: BmOpSlotType::Int, subtype: BmOpSlotSubType::Int(BmOpSlotSubTypeInt::Enum), enum_flags: flagsets::BMO_ENUM_CURVE_RESTRICTION },
        BmoSlotType { name: "extend_loop", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "regular", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "lock_x", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "lock_y", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "lock_z", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "interpolation", slot_type: BmOpSlotType::Int, subtype: BmOpSlotSubType::Int(BmOpSlotSubTypeInt::Enum), enum_flags: flagsets::BMO_ENUM_CURVE_INTERPOLATION_METHOD },
    ],
    slot_types_out: &[
    ],
    init: None,
    exec: "bmo_curve_edge_loops_between_selected_exec",
    type_flag: BmOpTypeFlag(2),
};

pub const BMO_DELETE_DEF: BmOpDefine = BmOpDefine {
    opname: "delete",
    slot_types_in: &[
        BmoSlotType { name: "geom", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::VERT | elem_subtype::EDGE | elem_subtype::FACE), enum_flags: &[] },
        BmoSlotType { name: "context", slot_type: BmOpSlotType::Int, subtype: BmOpSlotSubType::Int(BmOpSlotSubTypeInt::Enum), enum_flags: flagsets::BMO_ENUM_DELETE_CONTEXT },
    ],
    slot_types_out: &[
    ],
    init: None,
    exec: "bmo_delete_exec",
    type_flag: BmOpTypeFlag(14),
};

pub const BMO_DISSOLVE_EDGES_DEF: BmOpDefine = BmOpDefine {
    opname: "dissolve_edges",
    slot_types_in: &[
        BmoSlotType { name: "edges", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::EDGE), enum_flags: &[] },
        BmoSlotType { name: "use_verts", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "use_face_split", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "angle_threshold", slot_type: BmOpSlotType::Flt, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "use_preserve_quads", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
    ],
    slot_types_out: &[
        BmoSlotType { name: "region.out", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::FACE), enum_flags: &[] },
    ],
    init: Some("bmo_dissolve_edges_init"),
    exec: "bmo_dissolve_edges_exec",
    type_flag: BmOpTypeFlag(15),
};

pub const BMO_DISSOLVE_FACES_DEF: BmOpDefine = BmOpDefine {
    opname: "dissolve_faces",
    slot_types_in: &[
        BmoSlotType { name: "faces", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::FACE), enum_flags: &[] },
        BmoSlotType { name: "use_verts", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
    ],
    slot_types_out: &[
        BmoSlotType { name: "region.out", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::FACE), enum_flags: &[] },
    ],
    init: None,
    exec: "bmo_dissolve_faces_exec",
    type_flag: BmOpTypeFlag(15),
};

pub const BMO_DISSOLVE_VERTS_DEF: BmOpDefine = BmOpDefine {
    opname: "dissolve_verts",
    slot_types_in: &[
        BmoSlotType { name: "verts", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::VERT), enum_flags: &[] },
        BmoSlotType { name: "use_face_split", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "use_boundary_tear", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
    ],
    slot_types_out: &[
    ],
    init: None,
    exec: "bmo_dissolve_verts_exec",
    type_flag: BmOpTypeFlag(15),
};

pub const BMO_DISSOLVE_LIMIT_DEF: BmOpDefine = BmOpDefine {
    opname: "dissolve_limit",
    slot_types_in: &[
        BmoSlotType { name: "angle_limit", slot_type: BmOpSlotType::Flt, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "use_dissolve_boundaries", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "verts", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::VERT), enum_flags: &[] },
        BmoSlotType { name: "edges", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::EDGE), enum_flags: &[] },
        BmoSlotType { name: "delimit", slot_type: BmOpSlotType::Int, subtype: BmOpSlotSubType::Int(BmOpSlotSubTypeInt::Flag), enum_flags: flagsets::BMO_ENUM_DISSOLVE_LIMIT_FLAGS },
    ],
    slot_types_out: &[
        BmoSlotType { name: "region.out", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::FACE), enum_flags: &[] },
    ],
    init: None,
    exec: "bmo_dissolve_limit_exec",
    type_flag: BmOpTypeFlag(15),
};

pub const BMO_DISSOLVE_DEGENERATE_DEF: BmOpDefine = BmOpDefine {
    opname: "dissolve_degenerate",
    slot_types_in: &[
        BmoSlotType { name: "dist", slot_type: BmOpSlotType::Flt, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "edges", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::EDGE), enum_flags: &[] },
    ],
    slot_types_out: &[
    ],
    init: None,
    exec: "bmo_dissolve_degenerate_exec",
    type_flag: BmOpTypeFlag(15),
};

pub const BMO_DUPLICATE_DEF: BmOpDefine = BmOpDefine {
    opname: "duplicate",
    slot_types_in: &[
        BmoSlotType { name: "geom", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::VERT | elem_subtype::EDGE | elem_subtype::FACE), enum_flags: &[] },
        BmoSlotType { name: "dest", slot_type: BmOpSlotType::Ptr, subtype: BmOpSlotSubType::Ptr(BmOpSlotSubTypePtr::BMesh), enum_flags: &[] },
        BmoSlotType { name: "use_select_history", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "use_edge_flip_from_face", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
    ],
    slot_types_out: &[
        BmoSlotType { name: "geom_orig.out", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::VERT | elem_subtype::EDGE | elem_subtype::FACE), enum_flags: &[] },
        BmoSlotType { name: "geom.out", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::VERT | elem_subtype::EDGE | elem_subtype::FACE), enum_flags: &[] },
        BmoSlotType { name: "vert_map.out", slot_type: BmOpSlotType::Mapping, subtype: BmOpSlotSubType::Map(BmOpSlotSubTypeMap::Elem), enum_flags: &[] },
        BmoSlotType { name: "edge_map.out", slot_type: BmOpSlotType::Mapping, subtype: BmOpSlotSubType::Map(BmOpSlotSubTypeMap::Elem), enum_flags: &[] },
        BmoSlotType { name: "face_map.out", slot_type: BmOpSlotType::Mapping, subtype: BmOpSlotSubType::Map(BmOpSlotSubTypeMap::Elem), enum_flags: &[] },
        BmoSlotType { name: "boundary_map.out", slot_type: BmOpSlotType::Mapping, subtype: BmOpSlotSubType::Map(BmOpSlotSubTypeMap::Elem), enum_flags: &[] },
        BmoSlotType { name: "isovert_map.out", slot_type: BmOpSlotType::Mapping, subtype: BmOpSlotSubType::Map(BmOpSlotSubTypeMap::Elem), enum_flags: &[] },
    ],
    init: None,
    exec: "bmo_duplicate_exec",
    type_flag: BmOpTypeFlag(6),
};

pub const BMO_HOLES_FILL_DEF: BmOpDefine = BmOpDefine {
    opname: "holes_fill",
    slot_types_in: &[
        BmoSlotType { name: "edges", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::EDGE), enum_flags: &[] },
        BmoSlotType { name: "sides", slot_type: BmOpSlotType::Int, subtype: BmOpSlotSubType::None, enum_flags: &[] },
    ],
    slot_types_out: &[
        BmoSlotType { name: "faces.out", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::FACE), enum_flags: &[] },
    ],
    init: None,
    exec: "bmo_holes_fill_exec",
    type_flag: BmOpTypeFlag(6),
};

pub const BMO_FACE_ATTRIBUTE_FILL_DEF: BmOpDefine = BmOpDefine {
    opname: "face_attribute_fill",
    slot_types_in: &[
        BmoSlotType { name: "faces", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::FACE), enum_flags: &[] },
        BmoSlotType { name: "use_normals", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "use_data", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
    ],
    slot_types_out: &[
        BmoSlotType { name: "faces_fail.out", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::FACE), enum_flags: &[] },
    ],
    init: None,
    exec: "bmo_face_attribute_fill_exec",
    type_flag: BmOpTypeFlag(2),
};

pub const BMO_OFFSET_EDGELOOPS_DEF: BmOpDefine = BmOpDefine {
    opname: "offset_edgeloops",
    slot_types_in: &[
        BmoSlotType { name: "edges", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::EDGE), enum_flags: &[] },
        BmoSlotType { name: "use_cap_endpoint", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
    ],
    slot_types_out: &[
        BmoSlotType { name: "edges.out", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::EDGE), enum_flags: &[] },
    ],
    init: None,
    exec: "bmo_offset_edgeloops_exec",
    type_flag: BmOpTypeFlag(6),
};

pub const BMO_EDGELOOP_FILL_DEF: BmOpDefine = BmOpDefine {
    opname: "edgeloop_fill",
    slot_types_in: &[
        BmoSlotType { name: "edges", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::EDGE), enum_flags: &[] },
        BmoSlotType { name: "mat_nr", slot_type: BmOpSlotType::Int, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "use_smooth", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
    ],
    slot_types_out: &[
        BmoSlotType { name: "faces.out", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::FACE), enum_flags: &[] },
    ],
    init: None,
    exec: "bmo_edgeloop_fill_exec",
    type_flag: BmOpTypeFlag(6),
};

pub const BMO_EDGENET_FILL_DEF: BmOpDefine = BmOpDefine {
    opname: "edgenet_fill",
    slot_types_in: &[
        BmoSlotType { name: "edges", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::EDGE), enum_flags: &[] },
        BmoSlotType { name: "mat_nr", slot_type: BmOpSlotType::Int, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "use_smooth", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "sides", slot_type: BmOpSlotType::Int, subtype: BmOpSlotSubType::None, enum_flags: &[] },
    ],
    slot_types_out: &[
        BmoSlotType { name: "faces.out", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::FACE), enum_flags: &[] },
    ],
    init: None,
    exec: "bmo_edgenet_fill_exec",
    type_flag: BmOpTypeFlag(6),
};

pub const BMO_EDGENET_PREPARE_DEF: BmOpDefine = BmOpDefine {
    opname: "edgenet_prepare",
    slot_types_in: &[
        BmoSlotType { name: "edges", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::EDGE), enum_flags: &[] },
    ],
    slot_types_out: &[
        BmoSlotType { name: "edges.out", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::EDGE), enum_flags: &[] },
    ],
    init: None,
    exec: "bmo_edgenet_prepare_exec",
    type_flag: BmOpTypeFlag(0),
};

pub const BMO_EXTRUDE_DISCRETE_FACES_DEF: BmOpDefine = BmOpDefine {
    opname: "extrude_discrete_faces",
    slot_types_in: &[
        BmoSlotType { name: "faces", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::FACE), enum_flags: &[] },
        BmoSlotType { name: "use_normal_flip", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "use_select_history", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
    ],
    slot_types_out: &[
        BmoSlotType { name: "faces.out", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::FACE), enum_flags: &[] },
    ],
    init: None,
    exec: "bmo_extrude_discrete_faces_exec",
    type_flag: BmOpTypeFlag(2),
};

pub const BMO_EXTRUDE_EDGE_ONLY_DEF: BmOpDefine = BmOpDefine {
    opname: "extrude_edge_only",
    slot_types_in: &[
        BmoSlotType { name: "edges", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::EDGE), enum_flags: &[] },
        BmoSlotType { name: "use_normal_flip", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "mat_nr", slot_type: BmOpSlotType::Int, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "use_select_history", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
    ],
    slot_types_out: &[
        BmoSlotType { name: "geom.out", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::VERT | elem_subtype::EDGE | elem_subtype::FACE), enum_flags: &[] },
    ],
    init: None,
    exec: "bmo_extrude_edge_only_exec",
    type_flag: BmOpTypeFlag(2),
};

pub const BMO_EXTRUDE_FACE_REGION_DEF: BmOpDefine = BmOpDefine {
    opname: "extrude_face_region",
    slot_types_in: &[
        BmoSlotType { name: "geom", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::VERT | elem_subtype::EDGE | elem_subtype::FACE), enum_flags: &[] },
        BmoSlotType { name: "edges_exclude", slot_type: BmOpSlotType::Mapping, subtype: BmOpSlotSubType::Map(BmOpSlotSubTypeMap::Empty), enum_flags: &[] },
        BmoSlotType { name: "use_keep_orig", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "use_normal_flip", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "use_normal_from_adjacent", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "mat_nr", slot_type: BmOpSlotType::Int, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "use_dissolve_ortho_edges", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "use_select_history", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "skip_input_flip", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
    ],
    slot_types_out: &[
        BmoSlotType { name: "geom.out", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::VERT | elem_subtype::EDGE | elem_subtype::FACE), enum_flags: &[] },
    ],
    init: None,
    exec: "bmo_extrude_face_region_exec",
    type_flag: BmOpTypeFlag(2),
};

pub const BMO_EXTRUDE_VERT_INDIV_DEF: BmOpDefine = BmOpDefine {
    opname: "extrude_vert_indiv",
    slot_types_in: &[
        BmoSlotType { name: "verts", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::VERT), enum_flags: &[] },
        BmoSlotType { name: "use_select_history", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
    ],
    slot_types_out: &[
        BmoSlotType { name: "edges.out", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::EDGE), enum_flags: &[] },
        BmoSlotType { name: "verts.out", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::VERT), enum_flags: &[] },
    ],
    init: None,
    exec: "bmo_extrude_vert_indiv_exec",
    type_flag: BmOpTypeFlag(4),
};

pub const BMO_FIND_DOUBLES_DEF: BmOpDefine = BmOpDefine {
    opname: "find_doubles",
    slot_types_in: &[
        BmoSlotType { name: "verts", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::VERT), enum_flags: &[] },
        BmoSlotType { name: "keep_verts", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::VERT), enum_flags: &[] },
        BmoSlotType { name: "use_connected", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "dist", slot_type: BmOpSlotType::Flt, subtype: BmOpSlotSubType::None, enum_flags: &[] },
    ],
    slot_types_out: &[
        BmoSlotType { name: "targetmap.out", slot_type: BmOpSlotType::Mapping, subtype: BmOpSlotSubType::Map(BmOpSlotSubTypeMap::Elem), enum_flags: &[] },
    ],
    init: None,
    exec: "bmo_find_doubles_exec",
    type_flag: BmOpTypeFlag(0),
};

pub const BMO_FLIP_QUAD_TESSELLATION_DEF: BmOpDefine = BmOpDefine {
    opname: "flip_quad_tessellation",
    slot_types_in: &[
        BmoSlotType { name: "faces", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::FACE), enum_flags: &[] },
    ],
    slot_types_out: &[
    ],
    init: None,
    exec: "bmo_flip_quad_tessellation_exec",
    type_flag: BmOpTypeFlag(3),
};

pub const BMO_GRID_FILL_DEF: BmOpDefine = BmOpDefine {
    opname: "grid_fill",
    slot_types_in: &[
        BmoSlotType { name: "edges", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::EDGE), enum_flags: &[] },
        BmoSlotType { name: "mat_nr", slot_type: BmOpSlotType::Int, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "use_smooth", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "use_interp_simple", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
    ],
    slot_types_out: &[
        BmoSlotType { name: "faces.out", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::FACE), enum_flags: &[] },
    ],
    init: None,
    exec: "bmo_grid_fill_exec",
    type_flag: BmOpTypeFlag(6),
};

pub const BMO_INSET_INDIVIDUAL_DEF: BmOpDefine = BmOpDefine {
    opname: "inset_individual",
    slot_types_in: &[
        BmoSlotType { name: "faces", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::FACE), enum_flags: &[] },
        BmoSlotType { name: "thickness", slot_type: BmOpSlotType::Flt, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "depth", slot_type: BmOpSlotType::Flt, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "use_even_offset", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "use_interpolate", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "use_relative_offset", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
    ],
    slot_types_out: &[
        BmoSlotType { name: "faces.out", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::FACE), enum_flags: &[] },
    ],
    init: None,
    exec: "bmo_inset_individual_exec",
    type_flag: BmOpTypeFlag(2),
};

pub const BMO_INSET_REGION_DEF: BmOpDefine = BmOpDefine {
    opname: "inset_region",
    slot_types_in: &[
        BmoSlotType { name: "faces", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::FACE), enum_flags: &[] },
        BmoSlotType { name: "faces_exclude", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::FACE), enum_flags: &[] },
        BmoSlotType { name: "use_boundary", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "use_even_offset", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "use_interpolate", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "use_relative_offset", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "use_edge_rail", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "thickness", slot_type: BmOpSlotType::Flt, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "depth", slot_type: BmOpSlotType::Flt, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "use_outset", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
    ],
    slot_types_out: &[
        BmoSlotType { name: "faces.out", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::FACE), enum_flags: &[] },
    ],
    init: None,
    exec: "bmo_inset_region_exec",
    type_flag: BmOpTypeFlag(6),
};

pub const BMO_JOIN_TRIANGLES_DEF: BmOpDefine = BmOpDefine {
    opname: "join_triangles",
    slot_types_in: &[
        BmoSlotType { name: "faces", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::FACE), enum_flags: &[] },
        BmoSlotType { name: "cmp_seam", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "cmp_sharp", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "cmp_uvs", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "cmp_vcols", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "cmp_materials", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "angle_face_threshold", slot_type: BmOpSlotType::Flt, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "angle_shape_threshold", slot_type: BmOpSlotType::Flt, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "topology_influence", slot_type: BmOpSlotType::Flt, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "deselect_joined", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "merge_limit", slot_type: BmOpSlotType::Int, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "neighbor_debug", slot_type: BmOpSlotType::Int, subtype: BmOpSlotSubType::None, enum_flags: &[] },
    ],
    slot_types_out: &[
        BmoSlotType { name: "faces.out", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::FACE), enum_flags: &[] },
    ],
    init: None,
    exec: "bmo_join_triangles_exec",
    type_flag: BmOpTypeFlag(15),
};

pub const BMO_MESH_TO_BMESH_DEF: BmOpDefine = BmOpDefine {
    opname: "mesh_to_bmesh",
    slot_types_in: &[
        BmoSlotType { name: "mesh", slot_type: BmOpSlotType::Ptr, subtype: BmOpSlotSubType::Ptr(BmOpSlotSubTypePtr::Mesh), enum_flags: &[] },
        BmoSlotType { name: "object", slot_type: BmOpSlotType::Ptr, subtype: BmOpSlotSubType::Ptr(BmOpSlotSubTypePtr::Object), enum_flags: &[] },
        BmoSlotType { name: "use_shapekey", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
    ],
    slot_types_out: &[
    ],
    init: None,
    exec: "bmo_mesh_to_bmesh_exec",
    type_flag: BmOpTypeFlag(0),
};

pub const BMO_MIRROR_DEF: BmOpDefine = BmOpDefine {
    opname: "mirror",
    slot_types_in: &[
        BmoSlotType { name: "geom", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::VERT | elem_subtype::EDGE | elem_subtype::FACE), enum_flags: &[] },
        BmoSlotType { name: "matrix", slot_type: BmOpSlotType::Mat, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "merge_dist", slot_type: BmOpSlotType::Flt, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "axis", slot_type: BmOpSlotType::Int, subtype: BmOpSlotSubType::Int(BmOpSlotSubTypeInt::Enum), enum_flags: flagsets::BMO_ENUM_AXIS_XYZ },
        BmoSlotType { name: "mirror_u", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "mirror_v", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "mirror_udim", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "use_shapekey", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
    ],
    slot_types_out: &[
        BmoSlotType { name: "geom.out", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::VERT | elem_subtype::EDGE | elem_subtype::FACE), enum_flags: &[] },
    ],
    init: None,
    exec: "bmo_mirror_exec",
    type_flag: BmOpTypeFlag(14),
};

pub const BMO_OBJECT_LOAD_BMESH_DEF: BmOpDefine = BmOpDefine {
    opname: "object_load_bmesh",
    slot_types_in: &[
        BmoSlotType { name: "scene", slot_type: BmOpSlotType::Ptr, subtype: BmOpSlotSubType::Ptr(BmOpSlotSubTypePtr::Scene), enum_flags: &[] },
        BmoSlotType { name: "object", slot_type: BmOpSlotType::Ptr, subtype: BmOpSlotSubType::Ptr(BmOpSlotSubTypePtr::Object), enum_flags: &[] },
    ],
    slot_types_out: &[
    ],
    init: None,
    exec: "bmo_object_load_bmesh_exec",
    type_flag: BmOpTypeFlag(0),
};

pub const BMO_POINTMERGE_DEF: BmOpDefine = BmOpDefine {
    opname: "pointmerge",
    slot_types_in: &[
        BmoSlotType { name: "verts", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::VERT), enum_flags: &[] },
        BmoSlotType { name: "merge_co", slot_type: BmOpSlotType::Vec, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "vert_target", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::VERT | elem_subtype::IS_SINGLE), enum_flags: &[] },
    ],
    slot_types_out: &[
    ],
    init: None,
    exec: "bmo_pointmerge_exec",
    type_flag: BmOpTypeFlag(15),
};

pub const BMO_POINTMERGE_FACEDATA_DEF: BmOpDefine = BmOpDefine {
    opname: "pointmerge_facedata",
    slot_types_in: &[
        BmoSlotType { name: "verts", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::VERT), enum_flags: &[] },
        BmoSlotType { name: "vert_target", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::VERT | elem_subtype::IS_SINGLE), enum_flags: &[] },
    ],
    slot_types_out: &[
    ],
    init: None,
    exec: "bmo_pointmerge_facedata_exec",
    type_flag: BmOpTypeFlag(0),
};

pub const BMO_POKE_DEF: BmOpDefine = BmOpDefine {
    opname: "poke",
    slot_types_in: &[
        BmoSlotType { name: "faces", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::FACE), enum_flags: &[] },
        BmoSlotType { name: "offset", slot_type: BmOpSlotType::Flt, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "center_mode", slot_type: BmOpSlotType::Int, subtype: BmOpSlotSubType::Int(BmOpSlotSubTypeInt::Enum), enum_flags: flagsets::BMO_ENUM_POKE_CENTER_MODE },
        BmoSlotType { name: "use_relative_offset", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
    ],
    slot_types_out: &[
        BmoSlotType { name: "verts.out", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::VERT), enum_flags: &[] },
        BmoSlotType { name: "faces.out", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::FACE), enum_flags: &[] },
    ],
    init: None,
    exec: "bmo_poke_exec",
    type_flag: BmOpTypeFlag(14),
};

pub const BMO_RECALC_FACE_NORMALS_DEF: BmOpDefine = BmOpDefine {
    opname: "recalc_face_normals",
    slot_types_in: &[
        BmoSlotType { name: "faces", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::FACE), enum_flags: &[] },
    ],
    slot_types_out: &[
    ],
    init: None,
    exec: "bmo_recalc_face_normals_exec",
    type_flag: BmOpTypeFlag(3),
};

pub const BMO_RELAX_EDGE_LOOPS_DEF: BmOpDefine = BmOpDefine {
    opname: "relax_edge_loops",
    slot_types_in: &[
        BmoSlotType { name: "geom", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::EDGE), enum_flags: &[] },
        BmoSlotType { name: "interpolation", slot_type: BmOpSlotType::Int, subtype: BmOpSlotSubType::Int(BmOpSlotSubTypeInt::Enum), enum_flags: flagsets::BMO_ENUM_RELAX_EDGE_LOOPS_INTERPOLATION_METHOD },
        BmoSlotType { name: "iterations", slot_type: BmOpSlotType::Int, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "even_spacing", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
    ],
    slot_types_out: &[
    ],
    init: None,
    exec: "bmo_relax_edge_loops_exec",
    type_flag: BmOpTypeFlag(2),
};

pub const BMO_PLANAR_FACES_DEF: BmOpDefine = BmOpDefine {
    opname: "planar_faces",
    slot_types_in: &[
        BmoSlotType { name: "faces", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::FACE), enum_flags: &[] },
        BmoSlotType { name: "iterations", slot_type: BmOpSlotType::Int, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "factor", slot_type: BmOpSlotType::Flt, subtype: BmOpSlotSubType::None, enum_flags: &[] },
    ],
    slot_types_out: &[
        BmoSlotType { name: "geom.out", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::VERT | elem_subtype::EDGE | elem_subtype::FACE), enum_flags: &[] },
    ],
    init: None,
    exec: "bmo_planar_faces_exec",
    type_flag: BmOpTypeFlag(12),
};

pub const BMO_REGION_EXTEND_DEF: BmOpDefine = BmOpDefine {
    opname: "region_extend",
    slot_types_in: &[
        BmoSlotType { name: "geom", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::VERT | elem_subtype::EDGE | elem_subtype::FACE), enum_flags: &[] },
        BmoSlotType { name: "use_contract", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "use_faces", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "use_face_step", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
    ],
    slot_types_out: &[
        BmoSlotType { name: "geom.out", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::VERT | elem_subtype::EDGE | elem_subtype::FACE), enum_flags: &[] },
    ],
    init: None,
    exec: "bmo_region_extend_exec",
    type_flag: BmOpTypeFlag(12),
};

pub const BMO_REMOVE_DOUBLES_DEF: BmOpDefine = BmOpDefine {
    opname: "remove_doubles",
    slot_types_in: &[
        BmoSlotType { name: "verts", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::VERT), enum_flags: &[] },
        BmoSlotType { name: "use_connected", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "dist", slot_type: BmOpSlotType::Flt, subtype: BmOpSlotSubType::None, enum_flags: &[] },
    ],
    slot_types_out: &[
    ],
    init: None,
    exec: "bmo_remove_doubles_exec",
    type_flag: BmOpTypeFlag(15),
};

pub const BMO_REVERSE_COLORS_DEF: BmOpDefine = BmOpDefine {
    opname: "reverse_colors",
    slot_types_in: &[
        BmoSlotType { name: "faces", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::FACE), enum_flags: &[] },
        BmoSlotType { name: "color_index", slot_type: BmOpSlotType::Int, subtype: BmOpSlotSubType::None, enum_flags: &[] },
    ],
    slot_types_out: &[
    ],
    init: None,
    exec: "bmo_reverse_colors_exec",
    type_flag: BmOpTypeFlag(0),
};

pub const BMO_REVERSE_FACES_DEF: BmOpDefine = BmOpDefine {
    opname: "reverse_faces",
    slot_types_in: &[
        BmoSlotType { name: "faces", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::FACE), enum_flags: &[] },
        BmoSlotType { name: "flip_multires", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
    ],
    slot_types_out: &[
    ],
    init: None,
    exec: "bmo_reverse_faces_exec",
    type_flag: BmOpTypeFlag(3),
};

pub const BMO_REVERSE_UVS_DEF: BmOpDefine = BmOpDefine {
    opname: "reverse_uvs",
    slot_types_in: &[
        BmoSlotType { name: "faces", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::FACE), enum_flags: &[] },
    ],
    slot_types_out: &[
    ],
    init: None,
    exec: "bmo_reverse_uvs_exec",
    type_flag: BmOpTypeFlag(0),
};

pub const BMO_ROTATE_COLORS_DEF: BmOpDefine = BmOpDefine {
    opname: "rotate_colors",
    slot_types_in: &[
        BmoSlotType { name: "faces", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::FACE), enum_flags: &[] },
        BmoSlotType { name: "use_ccw", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "color_index", slot_type: BmOpSlotType::Int, subtype: BmOpSlotSubType::None, enum_flags: &[] },
    ],
    slot_types_out: &[
    ],
    init: None,
    exec: "bmo_rotate_colors_exec",
    type_flag: BmOpTypeFlag(0),
};

pub const BMO_ROTATE_DEF: BmOpDefine = BmOpDefine {
    opname: "rotate",
    slot_types_in: &[
        BmoSlotType { name: "cent", slot_type: BmOpSlotType::Vec, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "matrix", slot_type: BmOpSlotType::Mat, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "verts", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::VERT), enum_flags: &[] },
        BmoSlotType { name: "space", slot_type: BmOpSlotType::Mat, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "use_shapekey", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
    ],
    slot_types_out: &[
    ],
    init: None,
    exec: "bmo_rotate_exec",
    type_flag: BmOpTypeFlag(2),
};

pub const BMO_ROTATE_EDGES_DEF: BmOpDefine = BmOpDefine {
    opname: "rotate_edges",
    slot_types_in: &[
        BmoSlotType { name: "edges", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::EDGE), enum_flags: &[] },
        BmoSlotType { name: "use_ccw", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
    ],
    slot_types_out: &[
        BmoSlotType { name: "edges.out", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::EDGE), enum_flags: &[] },
    ],
    init: None,
    exec: "bmo_rotate_edges_exec",
    type_flag: BmOpTypeFlag(15),
};

pub const BMO_ROTATE_UVS_DEF: BmOpDefine = BmOpDefine {
    opname: "rotate_uvs",
    slot_types_in: &[
        BmoSlotType { name: "faces", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::FACE), enum_flags: &[] },
        BmoSlotType { name: "use_ccw", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
    ],
    slot_types_out: &[
    ],
    init: None,
    exec: "bmo_rotate_uvs_exec",
    type_flag: BmOpTypeFlag(0),
};

pub const BMO_SCALE_DEF: BmOpDefine = BmOpDefine {
    opname: "scale",
    slot_types_in: &[
        BmoSlotType { name: "vec", slot_type: BmOpSlotType::Vec, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "space", slot_type: BmOpSlotType::Mat, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "verts", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::VERT), enum_flags: &[] },
        BmoSlotType { name: "use_shapekey", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
    ],
    slot_types_out: &[
    ],
    init: None,
    exec: "bmo_scale_exec",
    type_flag: BmOpTypeFlag(2),
};

pub const BMO_SMOOTH_VERT_DEF: BmOpDefine = BmOpDefine {
    opname: "smooth_vert",
    slot_types_in: &[
        BmoSlotType { name: "verts", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::VERT), enum_flags: &[] },
        BmoSlotType { name: "factor", slot_type: BmOpSlotType::Flt, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "mirror_clip_x", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "mirror_clip_y", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "mirror_clip_z", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "clip_dist", slot_type: BmOpSlotType::Flt, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "use_axis_x", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "use_axis_y", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "use_axis_z", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
    ],
    slot_types_out: &[
    ],
    init: None,
    exec: "bmo_smooth_vert_exec",
    type_flag: BmOpTypeFlag(2),
};

pub const BMO_SMOOTH_LAPLACIAN_VERT_DEF: BmOpDefine = BmOpDefine {
    opname: "smooth_laplacian_vert",
    slot_types_in: &[
        BmoSlotType { name: "verts", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::VERT), enum_flags: &[] },
        BmoSlotType { name: "lambda_factor", slot_type: BmOpSlotType::Flt, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "lambda_border", slot_type: BmOpSlotType::Flt, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "use_x", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "use_y", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "use_z", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "preserve_volume", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
    ],
    slot_types_out: &[
    ],
    init: None,
    exec: "bmo_smooth_laplacian_vert_exec",
    type_flag: BmOpTypeFlag(2),
};

pub const BMO_SOLIDIFY_DEF: BmOpDefine = BmOpDefine {
    opname: "solidify",
    slot_types_in: &[
        BmoSlotType { name: "geom", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::VERT | elem_subtype::EDGE | elem_subtype::FACE), enum_flags: &[] },
        BmoSlotType { name: "thickness", slot_type: BmOpSlotType::Flt, subtype: BmOpSlotSubType::None, enum_flags: &[] },
    ],
    slot_types_out: &[
        BmoSlotType { name: "geom.out", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::VERT | elem_subtype::EDGE | elem_subtype::FACE), enum_flags: &[] },
    ],
    init: None,
    exec: "bmo_solidify_face_region_exec",
    type_flag: BmOpTypeFlag(6),
};

pub const BMO_SPIN_DEF: BmOpDefine = BmOpDefine {
    opname: "spin",
    slot_types_in: &[
        BmoSlotType { name: "geom", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::VERT | elem_subtype::EDGE | elem_subtype::FACE), enum_flags: &[] },
        BmoSlotType { name: "cent", slot_type: BmOpSlotType::Vec, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "axis", slot_type: BmOpSlotType::Vec, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "dvec", slot_type: BmOpSlotType::Vec, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "angle", slot_type: BmOpSlotType::Flt, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "space", slot_type: BmOpSlotType::Mat, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "steps", slot_type: BmOpSlotType::Int, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "use_merge", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "use_normal_flip", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "use_duplicate", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
    ],
    slot_types_out: &[
        BmoSlotType { name: "geom_last.out", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::VERT | elem_subtype::EDGE | elem_subtype::FACE), enum_flags: &[] },
    ],
    init: None,
    exec: "bmo_spin_exec",
    type_flag: BmOpTypeFlag(6),
};

pub const BMO_SPLIT_DEF: BmOpDefine = BmOpDefine {
    opname: "split",
    slot_types_in: &[
        BmoSlotType { name: "geom", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::VERT | elem_subtype::EDGE | elem_subtype::FACE), enum_flags: &[] },
        BmoSlotType { name: "dest", slot_type: BmOpSlotType::Ptr, subtype: BmOpSlotSubType::Ptr(BmOpSlotSubTypePtr::BMesh), enum_flags: &[] },
        BmoSlotType { name: "use_only_faces", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
    ],
    slot_types_out: &[
        BmoSlotType { name: "geom.out", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::VERT | elem_subtype::EDGE | elem_subtype::FACE), enum_flags: &[] },
        BmoSlotType { name: "boundary_map.out", slot_type: BmOpSlotType::Mapping, subtype: BmOpSlotSubType::Map(BmOpSlotSubTypeMap::Elem), enum_flags: &[] },
        BmoSlotType { name: "isovert_map.out", slot_type: BmOpSlotType::Mapping, subtype: BmOpSlotSubType::Map(BmOpSlotSubTypeMap::Elem), enum_flags: &[] },
    ],
    init: None,
    exec: "bmo_split_exec",
    type_flag: BmOpTypeFlag(6),
};

pub const BMO_SPLIT_EDGES_DEF: BmOpDefine = BmOpDefine {
    opname: "split_edges",
    slot_types_in: &[
        BmoSlotType { name: "edges", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::EDGE), enum_flags: &[] },
        BmoSlotType { name: "verts", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::VERT), enum_flags: &[] },
        BmoSlotType { name: "use_verts", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
    ],
    slot_types_out: &[
        BmoSlotType { name: "edges.out", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::EDGE), enum_flags: &[] },
    ],
    init: None,
    exec: "bmo_split_edges_exec",
    type_flag: BmOpTypeFlag(7),
};

pub const BMO_SUBDIVIDE_EDGES_DEF: BmOpDefine = BmOpDefine {
    opname: "subdivide_edges",
    slot_types_in: &[
        BmoSlotType { name: "edges", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::EDGE), enum_flags: &[] },
        BmoSlotType { name: "smooth", slot_type: BmOpSlotType::Flt, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "smooth_falloff", slot_type: BmOpSlotType::Int, subtype: BmOpSlotSubType::Int(BmOpSlotSubTypeInt::Enum), enum_flags: flagsets::BMO_ENUM_FALLOFF_TYPE },
        BmoSlotType { name: "fractal", slot_type: BmOpSlotType::Flt, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "along_normal", slot_type: BmOpSlotType::Flt, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "cuts", slot_type: BmOpSlotType::Int, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "seed", slot_type: BmOpSlotType::Int, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "custom_patterns", slot_type: BmOpSlotType::Mapping, subtype: BmOpSlotSubType::Map(BmOpSlotSubTypeMap::Internal), enum_flags: &[] },
        BmoSlotType { name: "edge_percents", slot_type: BmOpSlotType::Mapping, subtype: BmOpSlotSubType::Map(BmOpSlotSubTypeMap::Flt), enum_flags: &[] },
        BmoSlotType { name: "quad_corner_type", slot_type: BmOpSlotType::Int, subtype: BmOpSlotSubType::Int(BmOpSlotSubTypeInt::Enum), enum_flags: flagsets::BMO_ENUM_SUBDIVIDE_EDGES_QUAD_CORNER_TYPE },
        BmoSlotType { name: "use_grid_fill", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "use_single_edge", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "use_only_quads", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "use_sphere", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "use_smooth_even", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
    ],
    slot_types_out: &[
        BmoSlotType { name: "geom_inner.out", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::VERT | elem_subtype::EDGE | elem_subtype::FACE), enum_flags: &[] },
        BmoSlotType { name: "geom_split.out", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::VERT | elem_subtype::EDGE | elem_subtype::FACE), enum_flags: &[] },
        BmoSlotType { name: "geom.out", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::VERT | elem_subtype::EDGE | elem_subtype::FACE), enum_flags: &[] },
    ],
    init: None,
    exec: "bmo_subdivide_edges_exec",
    type_flag: BmOpTypeFlag(15),
};

pub const BMO_SUBDIVIDE_EDGERING_DEF: BmOpDefine = BmOpDefine {
    opname: "subdivide_edgering",
    slot_types_in: &[
        BmoSlotType { name: "edges", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::EDGE), enum_flags: &[] },
        BmoSlotType { name: "interp_mode", slot_type: BmOpSlotType::Int, subtype: BmOpSlotSubType::Int(BmOpSlotSubTypeInt::Enum), enum_flags: flagsets::BMO_ENUM_SUBDIVIDE_EDGERING_INTERP_MODE },
        BmoSlotType { name: "smooth", slot_type: BmOpSlotType::Flt, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "cuts", slot_type: BmOpSlotType::Int, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "profile_shape", slot_type: BmOpSlotType::Int, subtype: BmOpSlotSubType::Int(BmOpSlotSubTypeInt::Enum), enum_flags: flagsets::BMO_ENUM_FALLOFF_TYPE },
        BmoSlotType { name: "profile_shape_factor", slot_type: BmOpSlotType::Flt, subtype: BmOpSlotSubType::None, enum_flags: &[] },
    ],
    slot_types_out: &[
        BmoSlotType { name: "faces.out", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::FACE), enum_flags: &[] },
    ],
    init: None,
    exec: "bmo_subdivide_edgering_exec",
    type_flag: BmOpTypeFlag(15),
};

pub const BMO_BISECT_PLANE_DEF: BmOpDefine = BmOpDefine {
    opname: "bisect_plane",
    slot_types_in: &[
        BmoSlotType { name: "geom", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::VERT | elem_subtype::EDGE | elem_subtype::FACE), enum_flags: &[] },
        BmoSlotType { name: "dist", slot_type: BmOpSlotType::Flt, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "plane_co", slot_type: BmOpSlotType::Vec, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "plane_no", slot_type: BmOpSlotType::Vec, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "use_snap_center", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "clear_outer", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "clear_inner", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
    ],
    slot_types_out: &[
        BmoSlotType { name: "geom_cut.out", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::VERT | elem_subtype::EDGE), enum_flags: &[] },
        BmoSlotType { name: "geom.out", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::VERT | elem_subtype::EDGE | elem_subtype::FACE), enum_flags: &[] },
    ],
    init: None,
    exec: "bmo_bisect_plane_exec",
    type_flag: BmOpTypeFlag(15),
};

pub const BMO_SPACE_EDGE_LOOPS_EVENLY_DEF: BmOpDefine = BmOpDefine {
    opname: "space_edge_loops_evenly",
    slot_types_in: &[
        BmoSlotType { name: "geom", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::EDGE), enum_flags: &[] },
        BmoSlotType { name: "interpolation", slot_type: BmOpSlotType::Int, subtype: BmOpSlotSubType::Int(BmOpSlotSubTypeInt::Enum), enum_flags: flagsets::BMO_ENUM_SPACE_EDGE_LOOPS_EVENLY_INTERPOLATION_METHOD },
        BmoSlotType { name: "factor", slot_type: BmOpSlotType::Flt, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "lock_x", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "lock_y", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "lock_z", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
    ],
    slot_types_out: &[
    ],
    init: None,
    exec: "bmo_space_edge_loops_evenly_exec",
    type_flag: BmOpTypeFlag(2),
};

pub const BMO_SYMMETRIZE_DEF: BmOpDefine = BmOpDefine {
    opname: "symmetrize",
    slot_types_in: &[
        BmoSlotType { name: "input", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::VERT | elem_subtype::EDGE | elem_subtype::FACE), enum_flags: &[] },
        BmoSlotType { name: "direction", slot_type: BmOpSlotType::Int, subtype: BmOpSlotSubType::Int(BmOpSlotSubTypeInt::Enum), enum_flags: flagsets::BMO_ENUM_AXIS_NEG_XYZ_AND_XYZ },
        BmoSlotType { name: "dist", slot_type: BmOpSlotType::Flt, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "use_shapekey", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
    ],
    slot_types_out: &[
        BmoSlotType { name: "geom.out", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::VERT | elem_subtype::EDGE | elem_subtype::FACE), enum_flags: &[] },
    ],
    init: None,
    exec: "bmo_symmetrize_exec",
    type_flag: BmOpTypeFlag(14),
};

pub const BMO_FIT_EDGE_LOOPS_TO_ANNOTATION_DEF: BmOpDefine = BmOpDefine {
    opname: "fit_edge_loops_to_annotation",
    slot_types_in: &[
        BmoSlotType { name: "geom", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::EDGE), enum_flags: &[] },
        BmoSlotType { name: "factor", slot_type: BmOpSlotType::Flt, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "method", slot_type: BmOpSlotType::Int, subtype: BmOpSlotSubType::Int(BmOpSlotSubTypeInt::Enum), enum_flags: flagsets::BMO_ENUM_FIT_EDGE_LOOPS_TO_ANNOTATION_METHOD },
        BmoSlotType { name: "strokes", slot_type: BmOpSlotType::Ptr, subtype: BmOpSlotSubType::Ptr(BmOpSlotSubTypePtr::Struct), enum_flags: &[] },
        BmoSlotType { name: "lock_x", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "lock_y", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "lock_z", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
    ],
    slot_types_out: &[
    ],
    init: None,
    exec: "bmo_fit_edge_loops_to_annotation_exec",
    type_flag: BmOpTypeFlag(2),
};

pub const BMO_TRANSFORM_DEF: BmOpDefine = BmOpDefine {
    opname: "transform",
    slot_types_in: &[
        BmoSlotType { name: "matrix", slot_type: BmOpSlotType::Mat, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "space", slot_type: BmOpSlotType::Mat, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "verts", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::VERT), enum_flags: &[] },
        BmoSlotType { name: "use_shapekey", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
    ],
    slot_types_out: &[
    ],
    init: None,
    exec: "bmo_transform_exec",
    type_flag: BmOpTypeFlag(2),
};

pub const BMO_TRANSLATE_DEF: BmOpDefine = BmOpDefine {
    opname: "translate",
    slot_types_in: &[
        BmoSlotType { name: "vec", slot_type: BmOpSlotType::Vec, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "space", slot_type: BmOpSlotType::Mat, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "verts", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::VERT), enum_flags: &[] },
        BmoSlotType { name: "use_shapekey", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
    ],
    slot_types_out: &[
    ],
    init: None,
    exec: "bmo_translate_exec",
    type_flag: BmOpTypeFlag(2),
};

pub const BMO_TRIANGLE_FILL_DEF: BmOpDefine = BmOpDefine {
    opname: "triangle_fill",
    slot_types_in: &[
        BmoSlotType { name: "use_beauty", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "use_dissolve", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "edges", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::EDGE), enum_flags: &[] },
        BmoSlotType { name: "normal", slot_type: BmOpSlotType::Vec, subtype: BmOpSlotSubType::None, enum_flags: &[] },
    ],
    slot_types_out: &[
        BmoSlotType { name: "geom.out", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::VERT | elem_subtype::EDGE | elem_subtype::FACE), enum_flags: &[] },
    ],
    init: None,
    exec: "bmo_triangle_fill_exec",
    type_flag: BmOpTypeFlag(7),
};

pub const BMO_TRIANGULATE_DEF: BmOpDefine = BmOpDefine {
    opname: "triangulate",
    slot_types_in: &[
        BmoSlotType { name: "faces", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::FACE), enum_flags: &[] },
        BmoSlotType { name: "quad_method", slot_type: BmOpSlotType::Int, subtype: BmOpSlotSubType::Int(BmOpSlotSubTypeInt::Enum), enum_flags: flagsets::BMO_ENUM_TRIANGULATE_QUAD_METHOD },
        BmoSlotType { name: "ngon_method", slot_type: BmOpSlotType::Int, subtype: BmOpSlotSubType::Int(BmOpSlotSubTypeInt::Enum), enum_flags: flagsets::BMO_ENUM_TRIANGULATE_NGON_METHOD },
    ],
    slot_types_out: &[
        BmoSlotType { name: "edges.out", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::EDGE), enum_flags: &[] },
        BmoSlotType { name: "faces.out", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::FACE), enum_flags: &[] },
        BmoSlotType { name: "face_map.out", slot_type: BmOpSlotType::Mapping, subtype: BmOpSlotSubType::Map(BmOpSlotSubTypeMap::Elem), enum_flags: &[] },
        BmoSlotType { name: "face_map_double.out", slot_type: BmOpSlotType::Mapping, subtype: BmOpSlotSubType::Map(BmOpSlotSubTypeMap::Elem), enum_flags: &[] },
    ],
    init: None,
    exec: "bmo_triangulate_exec",
    type_flag: BmOpTypeFlag(7),
};

pub const BMO_UNSUBDIVIDE_DEF: BmOpDefine = BmOpDefine {
    opname: "unsubdivide",
    slot_types_in: &[
        BmoSlotType { name: "verts", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::VERT), enum_flags: &[] },
        BmoSlotType { name: "iterations", slot_type: BmOpSlotType::Int, subtype: BmOpSlotSubType::None, enum_flags: &[] },
    ],
    slot_types_out: &[
    ],
    init: None,
    exec: "bmo_unsubdivide_exec",
    type_flag: BmOpTypeFlag(15),
};

pub const BMO_WELD_VERTS_DEF: BmOpDefine = BmOpDefine {
    opname: "weld_verts",
    slot_types_in: &[
        BmoSlotType { name: "targetmap", slot_type: BmOpSlotType::Mapping, subtype: BmOpSlotSubType::Map(BmOpSlotSubTypeMap::Elem), enum_flags: &[] },
        BmoSlotType { name: "use_centroid", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "average_vert_data", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
    ],
    slot_types_out: &[
    ],
    init: None,
    exec: "bmo_weld_verts_exec",
    type_flag: BmOpTypeFlag(15),
};

pub const BMO_WIREFRAME_DEF: BmOpDefine = BmOpDefine {
    opname: "wireframe",
    slot_types_in: &[
        BmoSlotType { name: "faces", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::FACE), enum_flags: &[] },
        BmoSlotType { name: "thickness", slot_type: BmOpSlotType::Flt, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "offset", slot_type: BmOpSlotType::Flt, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "use_replace", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "use_boundary", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "use_even_offset", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "use_crease", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "crease_weight", slot_type: BmOpSlotType::Flt, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "use_relative_offset", slot_type: BmOpSlotType::Bool, subtype: BmOpSlotSubType::None, enum_flags: &[] },
        BmoSlotType { name: "material_offset", slot_type: BmOpSlotType::Int, subtype: BmOpSlotSubType::None, enum_flags: &[] },
    ],
    slot_types_out: &[
        BmoSlotType { name: "faces.out", slot_type: BmOpSlotType::ElementBuf, subtype: BmOpSlotSubType::Elem(elem_subtype::FACE), enum_flags: &[] },
    ],
    init: None,
    exec: "bmo_wireframe_exec",
    type_flag: BmOpTypeFlag(14),
};

/// All operator definitions, in upstream table order.
pub const BMO_OPDEFINES: &[BmOpDefine] = &[
    BMO_AVERAGE_VERT_FACEDATA_DEF,
    BMO_BEAUTIFY_FILL_DEF,
    BMO_BEVEL_DEF,
    BMO_BISECT_EDGES_DEF,
    BMO_BMESH_TO_MESH_DEF,
    BMO_BRIDGE_LOOPS_DEF,
    BMO_CIRCULARIZE_DEF,
    BMO_FLATTEN_DEF,
    BMO_COLLAPSE_DEF,
    BMO_COLLAPSE_UVS_DEF,
    BMO_CONNECT_VERTS_DEF,
    BMO_CONNECT_VERTS_CONCAVE_DEF,
    BMO_CONNECT_VERTS_NONPLANAR_DEF,
    BMO_CONNECT_VERT_PAIR_DEF,
    BMO_CONTEXTUAL_CREATE_DEF,
    BMO_CONVEX_HULL_DEF,
    BMO_CREATE_CIRCLE_DEF,
    BMO_CREATE_CONE_DEF,
    BMO_CREATE_CUBE_DEF,
    BMO_CREATE_GRID_DEF,
    BMO_CREATE_ICOSPHERE_DEF,
    BMO_CREATE_MONKEY_DEF,
    BMO_CREATE_QUADSPHERE_DEF,
    BMO_CREATE_UVSPHERE_DEF,
    BMO_CREATE_VERT_DEF,
    BMO_CURVE_EDGE_LOOPS_BETWEEN_SELECTED_DEF,
    BMO_DELETE_DEF,
    BMO_DISSOLVE_EDGES_DEF,
    BMO_DISSOLVE_FACES_DEF,
    BMO_DISSOLVE_VERTS_DEF,
    BMO_DISSOLVE_LIMIT_DEF,
    BMO_DISSOLVE_DEGENERATE_DEF,
    BMO_DUPLICATE_DEF,
    BMO_HOLES_FILL_DEF,
    BMO_FACE_ATTRIBUTE_FILL_DEF,
    BMO_OFFSET_EDGELOOPS_DEF,
    BMO_EDGELOOP_FILL_DEF,
    BMO_EDGENET_FILL_DEF,
    BMO_EDGENET_PREPARE_DEF,
    BMO_EXTRUDE_DISCRETE_FACES_DEF,
    BMO_EXTRUDE_EDGE_ONLY_DEF,
    BMO_EXTRUDE_FACE_REGION_DEF,
    BMO_EXTRUDE_VERT_INDIV_DEF,
    BMO_FIND_DOUBLES_DEF,
    BMO_FLIP_QUAD_TESSELLATION_DEF,
    BMO_GRID_FILL_DEF,
    BMO_INSET_INDIVIDUAL_DEF,
    BMO_INSET_REGION_DEF,
    BMO_JOIN_TRIANGLES_DEF,
    BMO_MESH_TO_BMESH_DEF,
    BMO_MIRROR_DEF,
    BMO_OBJECT_LOAD_BMESH_DEF,
    BMO_POINTMERGE_DEF,
    BMO_POINTMERGE_FACEDATA_DEF,
    BMO_POKE_DEF,
    BMO_RECALC_FACE_NORMALS_DEF,
    BMO_RELAX_EDGE_LOOPS_DEF,
    BMO_PLANAR_FACES_DEF,
    BMO_REGION_EXTEND_DEF,
    BMO_REMOVE_DOUBLES_DEF,
    BMO_REVERSE_COLORS_DEF,
    BMO_REVERSE_FACES_DEF,
    BMO_REVERSE_UVS_DEF,
    BMO_ROTATE_COLORS_DEF,
    BMO_ROTATE_DEF,
    BMO_ROTATE_EDGES_DEF,
    BMO_ROTATE_UVS_DEF,
    BMO_SCALE_DEF,
    BMO_SMOOTH_VERT_DEF,
    BMO_SMOOTH_LAPLACIAN_VERT_DEF,
    BMO_SOLIDIFY_DEF,
    BMO_SPIN_DEF,
    BMO_SPLIT_DEF,
    BMO_SPLIT_EDGES_DEF,
    BMO_SUBDIVIDE_EDGES_DEF,
    BMO_SUBDIVIDE_EDGERING_DEF,
    BMO_BISECT_PLANE_DEF,
    BMO_SPACE_EDGE_LOOPS_EVENLY_DEF,
    BMO_SYMMETRIZE_DEF,
    BMO_FIT_EDGE_LOOPS_TO_ANNOTATION_DEF,
    BMO_TRANSFORM_DEF,
    BMO_TRANSLATE_DEF,
    BMO_TRIANGLE_FILL_DEF,
    BMO_TRIANGULATE_DEF,
    BMO_UNSUBDIVIDE_DEF,
    BMO_WELD_VERTS_DEF,
    BMO_WIREFRAME_DEF,
];
pub const BMO_OPDEFINES_TOTAL: usize = BMO_OPDEFINES.len();

/// Index of an operator by name, or `None` (upstream returns -1).
pub fn bmo_opcode_from_opname(opname: &str) -> Option<usize> {
    BMO_OPDEFINES.iter().position(|d| d.opname == opname)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn table_sanity() {
        assert_eq!(BMO_OPDEFINES_TOTAL, BMO_OPDEFINES.len());
        assert!(BMO_OPDEFINES_TOTAL >= 80);
        let delete = &BMO_OPDEFINES[bmo_opcode_from_opname("delete").unwrap()];
        assert_eq!(delete.exec, "bmo_delete_exec");
        assert!(delete.slot_types_in.iter().any(|s| s.name == "context" && !s.enum_flags.is_empty()));
        assert!(bmo_opcode_from_opname("no_such_op").is_none());
        // Names unique, slot counts within BMO_OP_MAX_SLOTS (21).
        let mut names: Vec<_> = BMO_OPDEFINES.iter().map(|d| d.opname).collect();
        names.sort_unstable(); names.dedup();
        assert_eq!(names.len(), BMO_OPDEFINES.len());
        for d in BMO_OPDEFINES {
            assert!(d.slot_types_in.len() <= 21 && d.slot_types_out.len() <= 21, "{}", d.opname);
            assert!(d.exec.starts_with("bmo_") && d.exec.ends_with("_exec"));
        }
    }
}

// CustomData: typed per-element data layers for geometry
// (vertex groups, UVs, colours, normals, shape keys, generic
// attributes, ...), with layer lookup/active/render selection,
// copying, interpolation, corner swapping, collapse math
// (equal/multiply/add/min-max/mix), merging layouts, BMesh-style
// per-element blocks, external-file layers, and data transfer.
//
// Self-contained: layer payloads are owned typed values instead of
// raw buffers with C callbacks; the per-type behaviour table
// (`layer_type_info`) drives defaults, sizes, interpolation and
// math. Omissions (named): .blend serialisation (only the
// write-preparation filtering is modelled), implicit-sharing
// refcounts (clone-on-write via `Rc` + `make_mut` instead),
// Python BMesh element pointers (stored as opaque ids), and
// versioning fixups for ancient files beyond name/flag sanitation.

use std::collections::HashMap;
use std::rc::Rc;

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/customdata.cc";
pub const ORIGINAL_LINES: u32 = 5136;
pub const STATUS: &str = "written-partial";

// ---- layer types ------------------------------------------------------------

pub const CD_AUTO_FROM_NAME: i32 = -1;
pub const CD_MDEFORMVERT: i32 = 2;
pub const CD_MFACE: i32 = 4;
pub const CD_MTFACE: i32 = 5;
pub const CD_MCOL: i32 = 6;
pub const CD_ORIGINDEX: i32 = 7;
pub const CD_NORMAL: i32 = 8;
pub const CD_PROP_FLOAT: i32 = 10;
pub const CD_PROP_INT32: i32 = 11;
pub const CD_PROP_STRING: i32 = 12;
pub const CD_ORIGSPACE: i32 = 13;
pub const CD_ORCO: i32 = 14;
pub const CD_PROP_BYTE_COLOR: i32 = 17;
pub const CD_TANGENT: i32 = 18;
pub const CD_MDISPS: i32 = 19;
pub const CD_PROP_FLOAT4X4: i32 = 20;
pub const CD_PROP_INT16_2D: i32 = 22;
pub const CD_CLOTH_ORCO: i32 = 23;
pub const CD_PROP_FLOAT4: i32 = 24;
pub const CD_SHAPE_KEYINDEX: i32 = 27;
pub const CD_SHAPEKEY: i32 = 28;
pub const CD_ORIGSPACE_MLOOP: i32 = 31;
pub const CD_BM_ELEM_PYPTR: i32 = 33;
pub const CD_GRID_PAINT_MASK: i32 = 35;
pub const CD_MLOOPTANGENT: i32 = 39;
pub const CD_TESSLOOPNORMAL: i32 = 40;
pub const CD_PROP_INT8: i32 = 45;
pub const CD_PROP_INT32_2D: i32 = 46;
pub const CD_PROP_COLOR: i32 = 47;
pub const CD_PROP_FLOAT3: i32 = 48;
pub const CD_PROP_FLOAT2: i32 = 49;
pub const CD_PROP_BOOL: i32 = 50;
pub const CD_PROP_QUATERNION: i32 = 52;
pub const CD_NUMTYPES: usize = 53;

pub const MAX_MTFACE: i32 = 8;
pub const MAX_CUSTOMDATA_LAYER_NAME: usize = 68;
pub const MAX_CUSTOMDATA_LAYER_NAME_NO_PREFIX: usize = 64;

pub const CD_FLAG_NOCOPY: i32 = 1 << 0;
pub const CD_FLAG_UNUSED: i32 = 1 << 1;
pub const CD_FLAG_TEMPORARY: i32 = (1 << 2) | CD_FLAG_NOCOPY;
pub const CD_FLAG_EXTERNAL: i32 = 1 << 3;
pub const CD_FLAG_IN_MEMORY: i32 = 1 << 4;
pub const CD_FLAG_RUNTIME_NOINTERP: i32 = 1 << 7;

pub const fn cd_mask(cd_type: i32) -> u64 {
    if cd_type < 0 || cd_type >= 64 {
        0
    } else {
        1u64 << cd_type
    }
}
pub const CD_MASK_ALL: u64 = u64::MAX;
pub const CD_MASK_PROP_ALL: u64 = cd_mask(CD_PROP_FLOAT)
    | cd_mask(CD_PROP_FLOAT2)
    | cd_mask(CD_PROP_FLOAT3)
    | cd_mask(CD_PROP_FLOAT4)
    | cd_mask(CD_PROP_INT32)
    | cd_mask(CD_PROP_COLOR)
    | cd_mask(CD_PROP_STRING)
    | cd_mask(CD_PROP_BYTE_COLOR)
    | cd_mask(CD_PROP_BOOL)
    | cd_mask(CD_PROP_INT8)
    | cd_mask(CD_PROP_INT16_2D)
    | cd_mask(CD_PROP_INT32_2D)
    | cd_mask(CD_PROP_QUATERNION)
    | cd_mask(CD_PROP_FLOAT4X4);
pub const CD_MASK_COLOR_ALL: u64 = cd_mask(CD_PROP_COLOR) | cd_mask(CD_PROP_BYTE_COLOR);
pub const CD_MASK_MULTIRES_GRIDS: u64 = cd_mask(CD_MDISPS) | cd_mask(CD_GRID_PAINT_MASK);

// ---- values -----------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub struct MDeformWeight {
    pub def_nr: i32,
    pub weight: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct MDisps {
    pub totdisp: i32,
    pub level: i32,
    pub disps: Vec<[f32; 3]>,
    pub hidden: Vec<bool>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum CdValue {
    Float(f32),
    Int(i32),
    Int8(i8),
    Int16_2d([i16; 2]),
    Int32_2d([i32; 2]),
    Bool(bool),
    Float2([f32; 2]),
    Float3([f32; 3]),
    Float4([f32; 4]),
    Color([f32; 4]),
    ByteColor([u8; 4]),
    Quaternion([f32; 4]),
    Float4x4([[f32; 4]; 4]),
    Str(String),
    DeformVert(Vec<MDeformWeight>),
    OrigIndex(i32),
    Normal([f32; 3]),
    ShapeKey([f32; 3]),
    OrigSpace { face: [f32; 4], uv: [[f32; 2]; 4] },
    TFace { uv: [[f32; 2]; 4], flag: u8 },
    MCol([u8; 4]),
    MDisps(MDisps),
    GridPaintMask(Vec<f32>),
    PyPtr(u64),
    Bytes(Vec<u8>),
}

impl CdValue {
    pub fn default_for(cd_type: i32) -> Self {
        match cd_type {
            CD_MDEFORMVERT => CdValue::DeformVert(Vec::new()),
            CD_MTFACE => CdValue::TFace { uv: [[0.0; 2]; 4], flag: 0 },
            CD_MCOL => CdValue::MCol([255, 255, 255, 255]),
            CD_ORIGINDEX => CdValue::OrigIndex(-1),
            CD_NORMAL | CD_TESSLOOPNORMAL => CdValue::Normal([0.0, 0.0, 1.0]),
            CD_PROP_FLOAT => CdValue::Float(0.0),
            CD_PROP_INT32 | CD_SHAPE_KEYINDEX => CdValue::Int(0),
            CD_PROP_STRING => CdValue::Str(String::new()),
            CD_ORIGSPACE | CD_ORIGSPACE_MLOOP => CdValue::OrigSpace {
                face: [0.0; 4],
                uv: [[0.0; 2]; 4],
            },
            CD_ORCO | CD_CLOTH_ORCO | CD_SHAPEKEY => CdValue::ShapeKey([0.0; 3]),
            CD_PROP_BYTE_COLOR => CdValue::ByteColor([0, 0, 0, 255]),
            CD_MDISPS => CdValue::MDisps(MDisps {
                totdisp: 0,
                level: 0,
                disps: Vec::new(),
                hidden: Vec::new(),
            }),
            CD_PROP_FLOAT4X4 => CdValue::Float4x4([
                [1.0, 0.0, 0.0, 0.0],
                [0.0, 1.0, 0.0, 0.0],
                [0.0, 0.0, 1.0, 0.0],
                [0.0, 0.0, 0.0, 1.0],
            ]),
            CD_PROP_INT16_2D => CdValue::Int16_2d([0, 0]),
            CD_PROP_FLOAT4 => CdValue::Float4([0.0; 4]),
            CD_BM_ELEM_PYPTR => CdValue::PyPtr(0),
            CD_GRID_PAINT_MASK => CdValue::GridPaintMask(Vec::new()),
            CD_MLOOPTANGENT => CdValue::Float3([1.0, 0.0, 0.0]),
            CD_PROP_INT8 => CdValue::Int8(0),
            CD_PROP_INT32_2D => CdValue::Int32_2d([0, 0]),
            CD_PROP_COLOR => CdValue::Color([0.0, 0.0, 0.0, 1.0]),
            CD_PROP_FLOAT3 => CdValue::Float3([0.0; 3]),
            CD_PROP_FLOAT2 => CdValue::Float2([0.0; 2]),
            CD_PROP_BOOL => CdValue::Bool(false),
            CD_PROP_QUATERNION => CdValue::Quaternion([1.0, 0.0, 0.0, 0.0]),
            _ => CdValue::Bytes(Vec::new()),
        }
    }

    fn as_floats(&self) -> Option<Vec<f32>> {
        Some(match self {
            CdValue::Float(v) => vec![*v],
            CdValue::Float2(v) => v.to_vec(),
            CdValue::Float3(v) | CdValue::Normal(v) | CdValue::ShapeKey(v) => v.to_vec(),
            CdValue::Float4(v) | CdValue::Color(v) | CdValue::Quaternion(v) => v.to_vec(),
            CdValue::ByteColor(v) | CdValue::MCol(v) => {
                v.iter().map(|&c| c as f32 / 255.0).collect()
            }
            CdValue::Bool(v) => vec![if *v { 1.0 } else { 0.0 }],
            _ => return None,
        })
    }
    fn with_floats(&self, f: &[f32]) -> CdValue {
        let g = |i: usize| f.get(i).copied().unwrap_or(0.0);
        let byte = |i: usize| (g(i).clamp(0.0, 1.0) * 255.0).round() as u8;
        match self {
            CdValue::Float(_) => CdValue::Float(g(0)),
            CdValue::Float2(_) => CdValue::Float2([g(0), g(1)]),
            CdValue::Float3(_) => CdValue::Float3([g(0), g(1), g(2)]),
            CdValue::Normal(_) => CdValue::Normal([g(0), g(1), g(2)]),
            CdValue::ShapeKey(_) => CdValue::ShapeKey([g(0), g(1), g(2)]),
            CdValue::Float4(_) => CdValue::Float4([g(0), g(1), g(2), g(3)]),
            CdValue::Color(_) => CdValue::Color([g(0), g(1), g(2), g(3)]),
            CdValue::Quaternion(_) => CdValue::Quaternion([g(0), g(1), g(2), g(3)]),
            CdValue::ByteColor(_) => CdValue::ByteColor([byte(0), byte(1), byte(2), byte(3)]),
            CdValue::MCol(_) => CdValue::MCol([byte(0), byte(1), byte(2), byte(3)]),
            CdValue::Bool(_) => CdValue::Bool(g(0) >= 0.5),
            other => other.clone(),
        }
    }
}

// ---- per-type behaviour table -----------------------------------------------

#[derive(Clone, Copy, Debug)]
pub struct LayerTypeInfo {
    pub size: usize,
    pub alignment: usize,
    pub struct_name: Option<&'static str>,
    pub default_name: Option<&'static str>,
    pub has_interp: bool,
    pub has_math: bool,
    pub layers_max: i32, // -1 = unlimited
    pub dynamic: bool,   // heap-owning payload
}

const fn info(
    size: usize,
    struct_name: Option<&'static str>,
    default_name: Option<&'static str>,
    has_interp: bool,
    has_math: bool,
) -> LayerTypeInfo {
    LayerTypeInfo {
        size,
        alignment: if size >= 8 { 8 } else if size >= 4 { 4 } else { 1 },
        struct_name,
        default_name,
        has_interp,
        has_math,
        layers_max: -1,
        dynamic: false,
    }
}

pub fn layer_type_info(cd_type: i32) -> Option<LayerTypeInfo> {
    let mut i = match cd_type {
        CD_MDEFORMVERT => info(16, Some("MDeformVert"), Some(""), true, false),
        CD_MFACE => info(20, Some("MFace"), None, false, false),
        CD_MTFACE => info(40, Some("MTFace"), Some("UVMap"), true, false),
        CD_MCOL => info(4, Some("MCol"), Some("Col"), true, true),
        CD_ORIGINDEX => info(4, Some("int"), None, false, false),
        CD_NORMAL => info(12, Some("float[3]"), None, true, true),
        CD_PROP_FLOAT => info(4, Some("float"), Some(""), true, true),
        CD_PROP_INT32 => info(4, Some("int"), Some(""), true, false),
        CD_PROP_STRING => info(8, Some("char*"), Some(""), false, false),
        CD_ORIGSPACE => info(48, Some("OrigSpaceFace"), None, true, false),
        CD_ORCO => info(12, Some("float[3]"), None, true, false),
        CD_PROP_BYTE_COLOR => info(4, Some("uchar[4]"), Some("Color"), true, true),
        CD_TANGENT => info(16, Some("float[4]"), None, false, false),
        CD_MDISPS => info(32, Some("MDisps"), None, false, false),
        CD_PROP_FLOAT4X4 => info(64, Some("float[4][4]"), Some(""), true, false),
        CD_PROP_INT16_2D => info(4, Some("short[2]"), Some(""), false, false),
        CD_CLOTH_ORCO => info(12, Some("float[3]"), None, true, false),
        CD_PROP_FLOAT4 => info(16, Some("float[4]"), Some(""), true, true),
        CD_SHAPE_KEYINDEX => info(4, Some("int"), None, false, false),
        CD_SHAPEKEY => info(12, Some("float[3]"), None, true, false),
        CD_ORIGSPACE_MLOOP => info(8, Some("float[2]"), None, true, true),
        CD_BM_ELEM_PYPTR => info(8, Some("void*"), None, false, false),
        CD_GRID_PAINT_MASK => info(16, Some("GridPaintMask"), None, false, false),
        CD_MLOOPTANGENT => info(12, Some("float[3]"), None, false, false),
        CD_TESSLOOPNORMAL => info(12, Some("float[3]"), None, true, false),
        CD_PROP_INT8 => info(1, Some("char"), Some(""), true, false),
        CD_PROP_INT32_2D => info(8, Some("int[2]"), Some(""), true, false),
        CD_PROP_COLOR => info(16, Some("float[4]"), Some("Color"), true, true),
        CD_PROP_FLOAT3 => info(12, Some("float[3]"), Some(""), true, true),
        CD_PROP_FLOAT2 => info(8, Some("float[2]"), Some("UVMap"), true, true),
        CD_PROP_BOOL => info(1, Some("bool"), Some(""), true, false),
        CD_PROP_QUATERNION => info(16, Some("float[4]"), Some(""), true, false),
        _ if (0..CD_NUMTYPES as i32).contains(&cd_type) => {
            info(0, None, None, false, false)
        }
        _ => return None,
    };
    if cd_type == CD_MTFACE {
        i.layers_max = MAX_MTFACE;
    }
    i.dynamic = matches!(
        cd_type,
        CD_MDEFORMVERT | CD_PROP_STRING | CD_MDISPS | CD_GRID_PAINT_MASK
    );
    Some(i)
}

pub fn layer_type_name(cd_type: i32) -> Option<&'static str> {
    Some(match cd_type {
        CD_MDEFORMVERT => "MDeformVert",
        CD_MFACE => "MFace",
        CD_MTFACE => "MTFace",
        CD_MCOL => "MCol",
        CD_ORIGINDEX => "OrigIndex",
        CD_NORMAL => "Normal",
        CD_PROP_FLOAT => "Float",
        CD_PROP_INT32 => "Int32",
        CD_PROP_STRING => "String",
        CD_ORIGSPACE => "OrigSpace",
        CD_ORCO => "OrCo",
        CD_PROP_BYTE_COLOR => "ByteColor",
        CD_TANGENT => "Tangent",
        CD_MDISPS => "MDisps",
        CD_PROP_FLOAT4X4 => "Float4x4",
        CD_PROP_INT16_2D => "Int16_2D",
        CD_CLOTH_ORCO => "ClothOrCo",
        CD_PROP_FLOAT4 => "Float4",
        CD_SHAPE_KEYINDEX => "ShapeKeyIndex",
        CD_SHAPEKEY => "ShapeKey",
        CD_ORIGSPACE_MLOOP => "OrigSpaceLoop",
        CD_BM_ELEM_PYPTR => "BMElemPyPtr",
        CD_GRID_PAINT_MASK => "GridPaintMask",
        CD_MLOOPTANGENT => "LoopTangent",
        CD_TESSLOOPNORMAL => "TessLoopNormal",
        CD_PROP_INT8 => "Int8",
        CD_PROP_INT32_2D => "Int32_2D",
        CD_PROP_COLOR => "Color",
        CD_PROP_FLOAT3 => "Float3",
        CD_PROP_FLOAT2 => "Float2",
        CD_PROP_BOOL => "Bool",
        CD_PROP_QUATERNION => "Quaternion",
        _ if (0..CD_NUMTYPES as i32).contains(&cd_type) => "Deprecated",
        _ => return None,
    })
}

pub fn custom_data_sizeof(cd_type: i32) -> usize {
    layer_type_info(cd_type).map_or(0, |i| i.size)
}
pub fn custom_data_layertype_is_singleton(cd_type: i32) -> bool {
    layer_type_info(cd_type).is_some_and(|i| i.default_name.is_none())
}
pub fn custom_data_layertype_is_dynamic(cd_type: i32) -> bool {
    layer_type_info(cd_type).is_some_and(|i| i.dynamic)
}
pub fn custom_data_layertype_layers_max(cd_type: i32) -> i32 {
    layer_type_info(cd_type).map_or(-1, |i| i.layers_max)
}

// ---- mesh masks -------------------------------------------------------------

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CustomDataMeshMasks {
    pub vmask: u64,
    pub emask: u64,
    pub fmask: u64,
    pub pmask: u64,
    pub lmask: u64,
}

impl CustomDataMeshMasks {
    pub fn update(&mut self, other: &Self) {
        self.vmask |= other.vmask;
        self.emask |= other.emask;
        self.fmask |= other.fmask;
        self.pmask |= other.pmask;
        self.lmask |= other.lmask;
    }
    pub fn are_matching(&self, other: &Self) -> bool {
        self == other
    }
    pub fn describe(&self) -> String {
        let names = |mask: u64| -> Vec<&'static str> {
            (0..CD_NUMTYPES as i32)
                .filter(|&t| mask & cd_mask(t) != 0)
                .filter_map(layer_type_name)
                .collect()
        };
        format!(
            "verts {:?}\nedges {:?}\nfaces {:?}\npolys {:?}\nloops {:?}",
            names(self.vmask),
            names(self.emask),
            names(self.fmask),
            names(self.pmask),
            names(self.lmask)
        )
    }
}

pub const CD_MASK_BAREMESH: CustomDataMeshMasks = CustomDataMeshMasks {
    vmask: cd_mask(CD_PROP_FLOAT3),
    emask: cd_mask(CD_PROP_INT32_2D),
    fmask: 0,
    pmask: 0,
    lmask: cd_mask(CD_PROP_INT32),
};
pub const CD_MASK_BAREMESH_ORIGINDEX: CustomDataMeshMasks = CustomDataMeshMasks {
    vmask: cd_mask(CD_PROP_FLOAT3) | cd_mask(CD_ORIGINDEX),
    emask: cd_mask(CD_PROP_INT32_2D) | cd_mask(CD_ORIGINDEX),
    fmask: 0,
    pmask: cd_mask(CD_ORIGINDEX),
    lmask: cd_mask(CD_PROP_INT32),
};
pub const CD_MASK_MESH: CustomDataMeshMasks = CustomDataMeshMasks {
    vmask: cd_mask(CD_PROP_FLOAT3) | cd_mask(CD_MDEFORMVERT) | CD_MASK_PROP_ALL,
    emask: CD_MASK_PROP_ALL,
    fmask: 0,
    pmask: CD_MASK_PROP_ALL,
    lmask: CD_MASK_MULTIRES_GRIDS | CD_MASK_PROP_ALL,
};
pub const CD_MASK_DERIVEDMESH: CustomDataMeshMasks = CustomDataMeshMasks {
    vmask: cd_mask(CD_ORIGINDEX)
        | cd_mask(CD_MDEFORMVERT)
        | cd_mask(CD_SHAPEKEY)
        | cd_mask(CD_ORCO)
        | cd_mask(CD_CLOTH_ORCO)
        | CD_MASK_PROP_ALL,
    emask: cd_mask(CD_ORIGINDEX) | CD_MASK_PROP_ALL,
    fmask: cd_mask(CD_ORIGINDEX) | cd_mask(CD_ORIGSPACE),
    pmask: cd_mask(CD_ORIGINDEX) | CD_MASK_PROP_ALL,
    lmask: cd_mask(CD_ORIGSPACE_MLOOP) | CD_MASK_PROP_ALL,
};
pub const CD_MASK_BMESH: CustomDataMeshMasks = CustomDataMeshMasks {
    vmask: cd_mask(CD_MDEFORMVERT)
        | cd_mask(CD_SHAPEKEY)
        | cd_mask(CD_SHAPE_KEYINDEX)
        | CD_MASK_PROP_ALL,
    emask: CD_MASK_PROP_ALL,
    fmask: 0,
    pmask: CD_MASK_PROP_ALL,
    lmask: CD_MASK_MULTIRES_GRIDS | CD_MASK_PROP_ALL,
};
pub const CD_MASK_EVERYTHING: CustomDataMeshMasks = CustomDataMeshMasks {
    vmask: cd_mask(CD_BM_ELEM_PYPTR)
        | cd_mask(CD_ORIGINDEX)
        | cd_mask(CD_MDEFORMVERT)
        | cd_mask(CD_ORCO)
        | cd_mask(CD_CLOTH_ORCO)
        | cd_mask(CD_SHAPEKEY)
        | cd_mask(CD_SHAPE_KEYINDEX)
        | CD_MASK_PROP_ALL,
    emask: cd_mask(CD_BM_ELEM_PYPTR) | cd_mask(CD_ORIGINDEX) | CD_MASK_PROP_ALL,
    fmask: cd_mask(CD_MFACE)
        | cd_mask(CD_ORIGINDEX)
        | cd_mask(CD_NORMAL)
        | cd_mask(CD_MTFACE)
        | cd_mask(CD_MCOL)
        | cd_mask(CD_ORIGSPACE)
        | cd_mask(CD_TESSLOOPNORMAL)
        | CD_MASK_PROP_ALL,
    pmask: cd_mask(CD_BM_ELEM_PYPTR) | cd_mask(CD_ORIGINDEX) | CD_MASK_PROP_ALL,
    lmask: cd_mask(CD_BM_ELEM_PYPTR)
        | CD_MASK_MULTIRES_GRIDS
        | cd_mask(CD_NORMAL)
        | cd_mask(CD_MLOOPTANGENT)
        | cd_mask(CD_ORIGSPACE_MLOOP)
        | CD_MASK_PROP_ALL,
};

// ---- layers -----------------------------------------------------------------

#[derive(Clone, Debug)]
pub struct CustomDataLayer {
    pub cd_type: i32,
    pub offset: usize,
    pub flag: i32,
    pub active: i32,
    pub active_rnd: i32,
    pub uid: i32,
    pub name: String,
    /// Shared payload; clone-on-write through `data_mut`.
    pub data: Option<Rc<Vec<CdValue>>>,
}

impl CustomDataLayer {
    fn new(cd_type: i32, name: String, totelem: usize, with_data: bool) -> Self {
        Self {
            cd_type,
            offset: 0,
            flag: 0,
            active: 0,
            active_rnd: 0,
            uid: 0,
            name,
            data: with_data.then(|| {
                Rc::new(vec![CdValue::default_for(cd_type); totelem])
            }),
        }
    }
    pub fn data(&self) -> Option<&[CdValue]> {
        self.data.as_deref().map(|v| v.as_slice())
    }
    pub fn data_mut(&mut self, totelem: usize) -> &mut Vec<CdValue> {
        let data = self
            .data
            .get_or_insert_with(|| Rc::new(vec![CdValue::default_for(self.cd_type); totelem]));
        let vec = Rc::make_mut(data);
        if vec.len() != totelem {
            vec.resize(totelem, CdValue::default_for(self.cd_type));
        }
        vec
    }
    pub fn is_shared(&self) -> bool {
        self.data.as_ref().is_some_and(|d| Rc::strong_count(d) > 1)
    }
}

#[derive(Clone, Debug, Default)]
pub struct CustomDataExternal {
    pub filepath: String,
}

#[derive(Clone, Debug)]
pub struct CustomData {
    pub layers: Vec<CustomDataLayer>,
    pub typemap: [i32; CD_NUMTYPES],
    pub totelem: usize,
    pub totsize: usize,
    pub external: Option<CustomDataExternal>,
}

impl Default for CustomData {
    fn default() -> Self {
        Self {
            layers: Vec::new(),
            // -1 = no layer of that type, as `update_typemap` leaves it.
            typemap: [-1; CD_NUMTYPES],
            totelem: 0,
            totsize: 0,
            external: None,
        }
    }
}

fn truncate_layer_name(name: &str) -> String {
    name.chars().take(MAX_CUSTOMDATA_LAYER_NAME - 1).collect()
}

impl CustomData {
    pub fn new(totelem: usize) -> Self {
        let mut cd = Self { totelem, ..Default::default() };
        cd.update_typemap();
        cd
    }
    pub fn totlayer(&self) -> usize {
        self.layers.len()
    }

    pub fn update_typemap(&mut self) {
        self.typemap = [-1; CD_NUMTYPES];
        for (i, layer) in self.layers.iter().enumerate() {
            if (0..CD_NUMTYPES as i32).contains(&layer.cd_type)
                && self.typemap[layer.cd_type as usize] < 0
            {
                self.typemap[layer.cd_type as usize] = i as i32;
            }
        }
    }
    pub fn typemap_is_valid(&self) -> bool {
        let mut copy = self.clone();
        copy.update_typemap();
        copy.typemap == self.typemap
    }

    fn update_offsets(&mut self) {
        let mut offset = 0usize;
        for layer in &mut self.layers {
            let info = layer_type_info(layer.cd_type);
            let align = info.map_or(1, |i| i.alignment.max(1));
            offset = offset.div_ceil(align) * align;
            layer.offset = offset;
            offset += info.map_or(0, |i| i.size);
        }
        self.totsize = offset;
    }

    // -- lookup ------------------------------------------------------------
    pub fn get_layer_index(&self, cd_type: i32) -> i32 {
        if (0..CD_NUMTYPES as i32).contains(&cd_type) {
            self.typemap[cd_type as usize]
        } else {
            -1
        }
    }
    pub fn get_layer_index_n(&self, cd_type: i32, n: usize) -> i32 {
        self.layers
            .iter()
            .enumerate()
            .filter(|(_, l)| l.cd_type == cd_type)
            .nth(n)
            .map_or(-1, |(i, _)| i as i32)
    }
    pub fn get_named_layer_index(&self, cd_type: i32, name: &str) -> i32 {
        self.layers
            .iter()
            .position(|l| l.cd_type == cd_type && l.name == name)
            .map_or(-1, |i| i as i32)
    }
    pub fn get_named_layer_index_notype(&self, name: &str) -> i32 {
        self.layers
            .iter()
            .position(|l| l.name == name)
            .map_or(-1, |i| i as i32)
    }
    fn active_index_of(&self, cd_type: i32, render: bool) -> i32 {
        let first = self.get_layer_index(cd_type);
        if first < 0 {
            return -1;
        }
        let n = if render {
            self.layers[first as usize].active_rnd
        } else {
            self.layers[first as usize].active
        };
        let idx = self.get_layer_index_n(cd_type, n.max(0) as usize);
        if idx < 0 { first } else { idx }
    }
    pub fn get_active_layer_index(&self, cd_type: i32) -> i32 {
        self.active_index_of(cd_type, false)
    }
    pub fn get_render_layer_index(&self, cd_type: i32) -> i32 {
        self.active_index_of(cd_type, true)
    }
    /// Position among layers of its type (the "n" of get_layer_n).
    pub fn get_named_layer(&self, cd_type: i32, name: &str) -> i32 {
        let idx = self.get_named_layer_index(cd_type, name);
        if idx < 0 {
            return -1;
        }
        self.layers[..=idx as usize]
            .iter()
            .filter(|l| l.cd_type == cd_type)
            .count() as i32
            - 1
    }
    pub fn get_active_layer(&self, cd_type: i32) -> i32 {
        let first = self.get_layer_index(cd_type);
        if first < 0 {
            -1
        } else {
            self.layers[first as usize].active
        }
    }
    pub fn get_render_layer(&self, cd_type: i32) -> i32 {
        let first = self.get_layer_index(cd_type);
        if first < 0 {
            -1
        } else {
            self.layers[first as usize].active_rnd
        }
    }
    pub fn get_active_layer_name(&self, cd_type: i32) -> Option<&str> {
        let idx = self.get_active_layer_index(cd_type);
        (idx >= 0).then(|| self.layers[idx as usize].name.as_str())
    }
    pub fn get_render_layer_name(&self, cd_type: i32) -> Option<&str> {
        let idx = self.get_render_layer_index(cd_type);
        (idx >= 0).then(|| self.layers[idx as usize].name.as_str())
    }
    pub fn has_layer(&self, cd_type: i32) -> bool {
        self.get_layer_index(cd_type) >= 0
    }
    pub fn has_layer_named(&self, cd_type: i32, name: &str) -> bool {
        self.get_named_layer_index(cd_type, name) >= 0
    }
    pub fn number_of_layers(&self, cd_type: i32) -> usize {
        self.layers.iter().filter(|l| l.cd_type == cd_type).count()
    }
    pub fn number_of_anonymous_layers(&self, cd_type: i32) -> usize {
        self.layers
            .iter()
            .filter(|l| l.cd_type == cd_type && l.name.is_empty())
            .count()
    }
    pub fn number_of_layers_typemask(&self, mask: u64) -> usize {
        self.layers.iter().filter(|l| mask & cd_mask(l.cd_type) != 0).count()
    }
    pub fn get_offset(&self, cd_type: i32) -> i32 {
        let idx = self.get_layer_index(cd_type);
        if idx < 0 { -1 } else { self.layers[idx as usize].offset as i32 }
    }
    pub fn get_n_offset(&self, cd_type: i32, n: usize) -> i32 {
        let idx = self.get_layer_index_n(cd_type, n);
        if idx < 0 { -1 } else { self.layers[idx as usize].offset as i32 }
    }
    pub fn get_offset_named(&self, cd_type: i32, name: &str) -> i32 {
        let idx = self.get_named_layer_index(cd_type, name);
        if idx < 0 { -1 } else { self.layers[idx as usize].offset as i32 }
    }
    pub fn get_layer_name(&self, cd_type: i32, n: usize) -> Option<&str> {
        let idx = self.get_layer_index_n(cd_type, n);
        (idx >= 0).then(|| self.layers[idx as usize].name.as_str())
    }

    // -- active / render / flags -------------------------------------------
    pub fn set_layer_active(&mut self, cd_type: i32, n: usize) {
        let first = self.get_layer_index(cd_type);
        if first >= 0 && n < self.number_of_layers(cd_type) {
            self.layers[first as usize].active = n as i32;
        }
    }
    pub fn set_layer_render(&mut self, cd_type: i32, n: usize) {
        let first = self.get_layer_index(cd_type);
        if first >= 0 && n < self.number_of_layers(cd_type) {
            self.layers[first as usize].active_rnd = n as i32;
        }
    }
    pub fn set_layer_active_index(&mut self, cd_type: i32, index: usize) {
        if self.layers.get(index).is_some_and(|l| l.cd_type == cd_type) {
            let pos = self.layers[..=index]
                .iter()
                .filter(|l| l.cd_type == cd_type)
                .count()
                - 1;
            self.set_layer_active(cd_type, pos);
        }
    }
    pub fn set_layer_render_index(&mut self, cd_type: i32, index: usize) {
        if self.layers.get(index).is_some_and(|l| l.cd_type == cd_type) {
            let pos = self.layers[..=index]
                .iter()
                .filter(|l| l.cd_type == cd_type)
                .count()
                - 1;
            self.set_layer_render(cd_type, pos);
        }
    }
    pub fn set_layer_flag(&mut self, cd_type: i32, n: usize, flag: i32) {
        let idx = self.get_layer_index_n(cd_type, n);
        if idx >= 0 {
            self.layers[idx as usize].flag |= flag;
        }
    }
    /// Mark every layer outside `mask` as no-copy.
    pub fn set_only_copy(&mut self, mask: u64) {
        for layer in &mut self.layers {
            if mask & cd_mask(layer.cd_type) == 0 {
                layer.flag |= CD_FLAG_NOCOPY;
            }
        }
    }

    // -- add / free ----------------------------------------------------------
    fn add_layer_internal(
        &mut self,
        cd_type: i32,
        name: Option<&str>,
        data: Option<Vec<CdValue>>,
    ) -> Option<usize> {
        let info = layer_type_info(cd_type)?;
        if info.layers_max >= 0 && self.number_of_layers(cd_type) >= info.layers_max as usize {
            return None;
        }
        if custom_data_layertype_is_singleton(cd_type) && self.has_layer(cd_type) {
            return Some(self.get_layer_index(cd_type) as usize);
        }
        let mut layer_name = match name {
            Some(n) => truncate_layer_name(n),
            None => info.default_name.unwrap_or("").to_string(),
        };
        // Anonymous layers keep the empty name; named ones uniquify.
        if !layer_name.is_empty() {
            let base = layer_name.clone();
            let mut suffix = 0;
            while self.has_layer_named(cd_type, &layer_name) {
                suffix += 1;
                layer_name = truncate_layer_name(&format!("{base}.{suffix:03}"));
            }
        }
        let mut layer = CustomDataLayer::new(cd_type, layer_name, self.totelem, data.is_none());
        if let Some(values) = data {
            let mut values = values;
            values.resize(self.totelem, CdValue::default_for(cd_type));
            layer.data = Some(Rc::new(values));
        }
        if layer.name.starts_with('.') {
            layer.flag |= CD_FLAG_RUNTIME_NOINTERP;
        }
        // Layers stay grouped by type.
        let insert_at = self
            .layers
            .iter()
            .rposition(|l| l.cd_type == cd_type)
            .map_or(self.layers.len(), |i| i + 1);
        self.layers.insert(insert_at, layer);
        self.update_typemap();
        self.update_offsets();
        Some(insert_at)
    }

    pub fn add_layer(&mut self, cd_type: i32) -> Option<usize> {
        self.add_layer_internal(cd_type, None, None)
    }
    pub fn add_layer_named(&mut self, cd_type: i32, name: &str) -> Option<usize> {
        self.add_layer_internal(cd_type, Some(name), None)
    }
    pub fn add_layer_with_data(
        &mut self,
        cd_type: i32,
        data: Vec<CdValue>,
    ) -> Option<usize> {
        self.add_layer_internal(cd_type, None, Some(data))
    }
    pub fn add_layer_named_with_data(
        &mut self,
        cd_type: i32,
        name: &str,
        data: Vec<CdValue>,
    ) -> Option<usize> {
        self.add_layer_internal(cd_type, Some(name), Some(data))
    }

    pub fn free_layer(&mut self, cd_type: i32, n: usize) -> bool {
        let idx = self.get_layer_index_n(cd_type, n);
        if idx < 0 {
            return false;
        }
        self.layers.remove(idx as usize);
        self.fix_active_after_removal(cd_type);
        self.update_typemap();
        self.update_offsets();
        true
    }
    pub fn free_layer_named(&mut self, cd_type: i32, name: &str) -> bool {
        let n = self.get_named_layer(cd_type, name);
        n >= 0 && self.free_layer(cd_type, n as usize)
    }
    pub fn free_layer_active(&mut self, cd_type: i32) -> bool {
        let n = self.get_active_layer(cd_type);
        n >= 0 && self.free_layer(cd_type, n as usize)
    }
    pub fn free_layers(&mut self, cd_type: i32) -> bool {
        let before = self.layers.len();
        self.layers.retain(|l| l.cd_type != cd_type);
        self.update_typemap();
        self.update_offsets();
        self.layers.len() != before
    }
    fn fix_active_after_removal(&mut self, cd_type: i32) {
        let count = self.number_of_layers(cd_type);
        let first = self.get_layer_index(cd_type);
        if first >= 0 {
            let layer = &mut self.layers[first as usize];
            layer.active = layer.active.clamp(0, count.saturating_sub(1) as i32);
            layer.active_rnd = layer.active_rnd.clamp(0, count.saturating_sub(1) as i32);
        }
    }

    pub fn reset(&mut self) {
        self.layers.clear();
        self.external = None;
        self.update_typemap();
        self.totsize = 0;
    }
    pub fn free(&mut self) {
        self.reset();
        self.totelem = 0;
    }

    /// Resize element count, preserving existing values.
    pub fn realloc(&mut self, totelem: usize) {
        self.totelem = totelem;
        for layer in &mut self.layers {
            if layer.data.is_some() {
                let _ = layer.data_mut(totelem);
            }
        }
    }

    pub fn ensure_layer_mutable(&mut self, index: usize) {
        if let Some(layer) = self.layers.get_mut(index) {
            let totelem = self.totelem;
            let _ = layer.data_mut(totelem);
        }
    }
    pub fn ensure_layers_mutable(&mut self) {
        for i in 0..self.layers.len() {
            self.ensure_layer_mutable(i);
        }
    }

    // -- data access ---------------------------------------------------------
    pub fn get_layer(&self, cd_type: i32) -> Option<&[CdValue]> {
        let idx = self.get_layer_index(cd_type);
        (idx >= 0).then(|| self.layers[idx as usize].data()).flatten()
    }
    pub fn get_layer_n(&self, cd_type: i32, n: usize) -> Option<&[CdValue]> {
        let idx = self.get_layer_index_n(cd_type, n);
        (idx >= 0).then(|| self.layers[idx as usize].data()).flatten()
    }
    pub fn get_layer_named(&self, cd_type: i32, name: &str) -> Option<&[CdValue]> {
        let idx = self.get_named_layer_index(cd_type, name);
        (idx >= 0).then(|| self.layers[idx as usize].data()).flatten()
    }
    pub fn get_layer_for_write(&mut self, cd_type: i32) -> Option<&mut Vec<CdValue>> {
        let idx = self.get_layer_index(cd_type);
        if idx < 0 {
            return None;
        }
        let totelem = self.totelem;
        Some(self.layers[idx as usize].data_mut(totelem))
    }
    pub fn get_layer_n_for_write(
        &mut self,
        cd_type: i32,
        n: usize,
    ) -> Option<&mut Vec<CdValue>> {
        let idx = self.get_layer_index_n(cd_type, n);
        if idx < 0 {
            return None;
        }
        let totelem = self.totelem;
        Some(self.layers[idx as usize].data_mut(totelem))
    }
    pub fn get_layer_named_for_write(
        &mut self,
        cd_type: i32,
        name: &str,
    ) -> Option<&mut Vec<CdValue>> {
        let idx = self.get_named_layer_index(cd_type, name);
        if idx < 0 {
            return None;
        }
        let totelem = self.totelem;
        Some(self.layers[idx as usize].data_mut(totelem))
    }
    /// Element `index` of the first layer of a type, for writing.
    pub fn get_for_write(&mut self, cd_type: i32, index: usize) -> Option<&mut CdValue> {
        self.get_layer_for_write(cd_type)?.get_mut(index)
    }

    pub fn set_layer_name(&mut self, cd_type: i32, n: usize, name: &str) -> bool {
        let idx = self.get_layer_index_n(cd_type, n);
        if idx < 0 {
            return false;
        }
        self.layers[idx as usize].name = truncate_layer_name(name);
        self.set_layer_unique_name(idx as usize);
        true
    }

    pub fn set_layer_unique_name(&mut self, index: usize) {
        if index >= self.layers.len() || self.layers[index].name.is_empty() {
            return;
        }
        let cd_type = self.layers[index].cd_type;
        let base = self.layers[index].name.clone();
        let dupe = |cd: &Self, candidate: &str| {
            cd.layers.iter().enumerate().any(|(i, l)| {
                i != index && l.cd_type == cd_type && l.name == candidate
            })
        };
        if !dupe(self, &base) {
            return;
        }
        let stem = match base.rsplit_once('.') {
            Some((b, s)) if s.len() == 3 && s.chars().all(|c| c.is_ascii_digit()) => {
                b.to_string()
            }
            _ => base,
        };
        for n in 1..1000 {
            let candidate = truncate_layer_name(&format!("{stem}.{n:03}"));
            if !dupe(self, &candidate) {
                self.layers[index].name = candidate;
                return;
            }
        }
    }
}

/// Max chars of `name` that fit alongside a ".001" style suffix.
pub fn custom_data_name_maxncpy_calc(name: &str) -> usize {
    name.len().min(MAX_CUSTOMDATA_LAYER_NAME_NO_PREFIX)
}

// ---- value operations -------------------------------------------------------

fn normalize3(v: [f32; 3]) -> [f32; 3] {
    let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if l > f32::EPSILON {
        [v[0] / l, v[1] / l, v[2] / l]
    } else {
        v
    }
}

/// Interpolate one element from weighted sources. Types without
/// interpolation take the first source (or the default).
pub fn interp_value(cd_type: i32, sources: &[CdValue], weights: &[f32]) -> CdValue {
    if sources.is_empty() {
        return CdValue::default_for(cd_type);
    }
    let info = layer_type_info(cd_type);
    if info.is_some_and(|i| !i.has_interp) {
        return sources[0].clone();
    }
    match &sources[0] {
        CdValue::DeformVert(_) => {
            let mut acc: HashMap<i32, f32> = HashMap::new();
            let mut order = Vec::new();
            for (i, s) in sources.iter().enumerate() {
                let w = weights.get(i).copied().unwrap_or(1.0);
                if let CdValue::DeformVert(dw) = s {
                    for weight in dw {
                        if !acc.contains_key(&weight.def_nr) {
                            order.push(weight.def_nr);
                        }
                        *acc.entry(weight.def_nr).or_insert(0.0) += weight.weight * w;
                    }
                }
            }
            CdValue::DeformVert(
                order
                    .into_iter()
                    .map(|nr| MDeformWeight { def_nr: nr, weight: acc[&nr] })
                    .filter(|w| w.weight != 0.0)
                    .collect(),
            )
        }
        CdValue::Int(_) | CdValue::OrigIndex(_) => {
            // Nearest source wins for integer layers.
            let best = weights
                .iter()
                .enumerate()
                .max_by(|a, b| a.1.partial_cmp(b.1).unwrap_or(std::cmp::Ordering::Equal))
                .map_or(0, |(i, _)| i);
            sources[best.min(sources.len() - 1)].clone()
        }
        CdValue::Quaternion(_) => {
            let mut acc = [0.0f32; 4];
            for (i, s) in sources.iter().enumerate() {
                let w = weights.get(i).copied().unwrap_or(1.0);
                if let Some(f) = s.as_floats() {
                    // Flip hemisphere toward the first source.
                    let dot: f32 = if i == 0 {
                        1.0
                    } else {
                        sources[0]
                            .as_floats()
                            .map(|f0| f.iter().zip(&f0).map(|(a, b)| a * b).sum())
                            .unwrap_or(1.0)
                    };
                    let sign = if dot < 0.0 { -1.0 } else { 1.0 };
                    for k in 0..4 {
                        acc[k] += f[k] * w * sign;
                    }
                }
            }
            let l = acc.iter().map(|v| v * v).sum::<f32>().sqrt();
            if l > f32::EPSILON {
                for v in &mut acc {
                    *v /= l;
                }
            }
            CdValue::Quaternion(acc)
        }
        CdValue::Float4x4(_) => {
            let mut acc = [[0.0f32; 4]; 4];
            for (i, s) in sources.iter().enumerate() {
                let w = weights.get(i).copied().unwrap_or(1.0);
                if let CdValue::Float4x4(m) = s {
                    for r in 0..4 {
                        for c in 0..4 {
                            acc[r][c] += m[r][c] * w;
                        }
                    }
                }
            }
            CdValue::Float4x4(acc)
        }
        CdValue::TFace { .. } => {
            let mut uv = [[0.0f32; 2]; 4];
            let mut flag = 0u8;
            for (i, s) in sources.iter().enumerate() {
                let w = weights.get(i).copied().unwrap_or(1.0);
                if let CdValue::TFace { uv: suv, flag: f } = s {
                    flag = *f;
                    for corner in 0..4 {
                        for k in 0..2 {
                            uv[corner][k] += suv[corner][k] * w;
                        }
                    }
                }
            }
            CdValue::TFace { uv, flag }
        }
        CdValue::OrigSpace { .. } => {
            let mut face = [0.0f32; 4];
            let mut uv = [[0.0f32; 2]; 4];
            for (i, s) in sources.iter().enumerate() {
                let w = weights.get(i).copied().unwrap_or(1.0);
                if let CdValue::OrigSpace { face: sf, uv: suv } = s {
                    for k in 0..4 {
                        face[k] += sf[k] * w;
                        for c in 0..2 {
                            uv[k][c] += suv[k][c] * w;
                        }
                    }
                }
            }
            CdValue::OrigSpace { face, uv }
        }
        first => match first.as_floats() {
            Some(template) => {
                let mut acc = vec![0.0f32; template.len()];
                for (i, s) in sources.iter().enumerate() {
                    let w = weights.get(i).copied().unwrap_or(1.0);
                    if let Some(f) = s.as_floats() {
                        for (k, v) in f.iter().enumerate() {
                            if k < acc.len() {
                                acc[k] += v * w;
                            }
                        }
                    }
                }
                let mut out = first.with_floats(&acc);
                if let CdValue::Normal(n) = out {
                    out = CdValue::Normal(normalize3(n));
                }
                out
            }
            None => first.clone(),
        },
    }
}

/// Swap corner data inside one element (quad corner permutation).
pub fn swap_corners_value(value: &mut CdValue, corner_indices: [usize; 4]) {
    match value {
        CdValue::TFace { uv, .. } => {
            let old = *uv;
            for (dst, &src) in corner_indices.iter().enumerate() {
                if src < 4 {
                    uv[dst] = old[src];
                }
            }
        }
        CdValue::OrigSpace { uv, .. } => {
            let old = *uv;
            for (dst, &src) in corner_indices.iter().enumerate() {
                if src < 4 {
                    uv[dst] = old[src];
                }
            }
        }
        CdValue::MDisps(m) => {
            // Displacement grids rotate with the quad; approximate by
            // reversing when the permutation is a reversal.
            if corner_indices == [3, 2, 1, 0] {
                m.disps.reverse();
                m.hidden.reverse();
            }
        }
        _ => {}
    }
}

/// Validate (and optionally fix) one element: non-finite floats.
pub fn validate_value(value: &mut CdValue, do_fixes: bool) -> bool {
    let mut valid = true;
    let mut check = |v: &mut f32| {
        if !v.is_finite() {
            valid = false;
            if do_fixes {
                *v = 0.0;
            }
        }
    };
    match value {
        CdValue::Float(v) => check(v),
        CdValue::Float2(v) => v.iter_mut().for_each(&mut check),
        CdValue::Float3(v) | CdValue::Normal(v) | CdValue::ShapeKey(v) => {
            v.iter_mut().for_each(&mut check)
        }
        CdValue::Float4(v) | CdValue::Color(v) | CdValue::Quaternion(v) => {
            v.iter_mut().for_each(&mut check)
        }
        CdValue::DeformVert(dw) => {
            for w in dw {
                check(&mut w.weight);
            }
        }
        _ => {}
    }
    valid
}

// Collapse math (equal / multiply / add / min-max / mix).
pub fn data_equals(a: &CdValue, b: &CdValue) -> bool {
    a == b
}
pub fn data_multiply(value: &mut CdValue, fac: f32) {
    if let Some(f) = value.as_floats() {
        *value = value.with_floats(&f.iter().map(|v| v * fac).collect::<Vec<_>>());
    }
}
pub fn data_add(dst: &mut CdValue, src: &CdValue) {
    if let (Some(a), Some(b)) = (dst.as_floats(), src.as_floats()) {
        let out: Vec<f32> = a
            .iter()
            .enumerate()
            .map(|(i, v)| v + b.get(i).copied().unwrap_or(0.0))
            .collect();
        *dst = dst.with_floats(&out);
    }
}
pub fn data_init_minmax(cd_type: i32) -> (CdValue, CdValue) {
    let template = CdValue::default_for(cd_type);
    match template.as_floats() {
        Some(f) => (
            template.with_floats(&vec![f32::MAX; f.len()]),
            template.with_floats(&vec![f32::MIN; f.len()]),
        ),
        None => (template.clone(), template),
    }
}
pub fn data_do_minmax(value: &CdValue, min: &mut CdValue, max: &mut CdValue) {
    if let (Some(v), Some(lo), Some(hi)) =
        (value.as_floats(), min.as_floats(), max.as_floats())
    {
        *min = min.with_floats(
            &lo.iter().enumerate().map(|(i, m)| m.min(v[i])).collect::<Vec<_>>(),
        );
        *max = max.with_floats(
            &hi.iter().enumerate().map(|(i, m)| m.max(v[i])).collect::<Vec<_>>(),
        );
    }
}

/// Mix `src` into `dst` by mode (CDT_MIX_* values) and factor.
pub fn data_mix_value(dst: &mut CdValue, src: &CdValue, mix_mode: i32, mix_factor: f32) {
    let (Some(d), Some(s)) = (dst.as_floats(), src.as_floats()) else {
        if mix_mode != -1 {
            *dst = src.clone();
        }
        return;
    };
    let out: Vec<f32> = d
        .iter()
        .enumerate()
        .map(|(i, &dv)| {
            let sv = s.get(i).copied().unwrap_or(0.0);
            if (mix_mode == 1 && dv < mix_factor) || (mix_mode == 2 && dv > mix_factor) {
                return dv;
            }
            let combined = match mix_mode {
                1 | 2 => return sv,
                16 => (dv + sv) * 0.5,
                17 => dv + sv,
                18 => dv - sv,
                19 => dv * sv,
                _ => sv,
            };
            dv + (combined - dv) * mix_factor
        })
        .collect();
    *dst = dst.with_floats(&out);
    if let CdValue::Normal(n) = dst {
        *n = normalize3(*n);
    }
}

pub fn data_copy_value(src: &CdValue) -> CdValue {
    // Python pointers are invalidated on copy in the original.
    match src {
        CdValue::PyPtr(_) => CdValue::PyPtr(0),
        other => other.clone(),
    }
}
pub fn data_set_default_value(cd_type: i32) -> CdValue {
    CdValue::default_for(cd_type)
}

// ---- whole-CustomData operations --------------------------------------------

impl CustomData {
    /// Copy layout (and optionally data) from `source`, honouring a
    /// type mask and no-copy flags.
    pub fn init_from(&mut self, source: &CustomData, mask: u64, totelem: usize) {
        self.reset();
        self.totelem = totelem;
        for layer in &source.layers {
            if mask & cd_mask(layer.cd_type) == 0 || layer.flag & CD_FLAG_NOCOPY != 0 {
                continue;
            }
            if let Some(idx) = self.add_layer_named(layer.cd_type, &layer.name) {
                self.layers[idx].flag = layer.flag;
                self.layers[idx].uid = layer.uid;
                if let Some(data) = layer.data() {
                    let values: Vec<CdValue> = (0..totelem)
                        .map(|i| {
                            data.get(i)
                                .map(data_copy_value)
                                .unwrap_or_else(|| CdValue::default_for(layer.cd_type))
                        })
                        .collect();
                    self.layers[idx].data = Some(Rc::new(values));
                }
            }
        }
        for layer in &source.layers {
            self.set_layer_active(
                layer.cd_type,
                source.get_active_layer(layer.cd_type).max(0) as usize,
            );
            self.set_layer_render(
                layer.cd_type,
                source.get_render_layer(layer.cd_type).max(0) as usize,
            );
        }
    }
    pub fn init_layout_from(&mut self, source: &CustomData, mask: u64) {
        let totelem = self.totelem;
        self.init_from(source, mask, totelem);
        for layer in &mut self.layers {
            layer.data = None;
        }
    }

    /// Add any layers of `source` missing here (by type+name).
    /// With `layout_only`, data is not copied. Returns true if the
    /// layout changed.
    pub fn merge(&mut self, source: &CustomData, mask: u64, layout_only: bool) -> bool {
        let mut changed = false;
        for layer in &source.layers {
            if mask & cd_mask(layer.cd_type) == 0 {
                continue;
            }
            if self.has_layer_named(layer.cd_type, &layer.name) {
                continue;
            }
            if let Some(idx) = self.add_layer_named(layer.cd_type, &layer.name) {
                changed = true;
                if !layout_only {
                    if let Some(data) = layer.data() {
                        let values: Vec<CdValue> = (0..self.totelem)
                            .map(|i| {
                                data.get(i)
                                    .map(data_copy_value)
                                    .unwrap_or_else(|| CdValue::default_for(layer.cd_type))
                            })
                            .collect();
                        self.layers[idx].data = Some(Rc::new(values));
                    }
                }
            }
        }
        changed
    }
    pub fn merge_layout(&mut self, source: &CustomData, mask: u64) -> bool {
        self.merge(source, mask, true)
    }

    /// Copy element data between matching layers.
    pub fn copy_data(&mut self, source: &CustomData, mask: u64, src_index: usize, dst_index: usize, count: usize) {
        for layer in &source.layers {
            if mask & cd_mask(layer.cd_type) == 0 || layer.flag & CD_FLAG_NOCOPY != 0 {
                continue;
            }
            let Some(src_data) = layer.data() else { continue };
            let totelem = self.totelem;
            let idx = self.get_named_layer_index(layer.cd_type, &layer.name);
            if idx < 0 {
                continue;
            }
            let dst = self.layers[idx as usize].data_mut(totelem);
            for n in 0..count {
                if let (Some(s), Some(d)) =
                    (src_data.get(src_index + n), dst.get_mut(dst_index + n))
                {
                    *d = data_copy_value(s);
                }
            }
        }
    }
    pub fn copy_data_layer(
        &mut self,
        source: &CustomData,
        cd_type: i32,
        src_n: usize,
        dst_n: usize,
        src_index: usize,
        dst_index: usize,
        count: usize,
    ) {
        let Some(src_data) = source.get_layer_n(cd_type, src_n).map(|d| d.to_vec()) else {
            return;
        };
        if let Some(dst) = self.get_layer_n_for_write(cd_type, dst_n) {
            for n in 0..count {
                if let (Some(s), Some(d)) =
                    (src_data.get(src_index + n), dst.get_mut(dst_index + n))
                {
                    *d = data_copy_value(s);
                }
            }
        }
    }
    pub fn copy_layer_type_data(
        &mut self,
        source: &CustomData,
        cd_type: i32,
        src_index: usize,
        dst_index: usize,
        count: usize,
    ) {
        self.copy_data(source, cd_mask(cd_type), src_index, dst_index, count);
    }
    /// Reset elements to defaults (freeing dynamic payloads).
    pub fn free_elem(&mut self, index: usize, count: usize) {
        let totelem = self.totelem;
        for layer in &mut self.layers {
            if layer.data.is_some() {
                let cd_type = layer.cd_type;
                let data = layer.data_mut(totelem);
                for i in index..(index + count).min(data.len()) {
                    data[i] = CdValue::default_for(cd_type);
                }
            }
        }
    }

    /// Interpolate destination element `dst_index` from weighted
    /// source elements, for every interpolatable layer.
    pub fn interp(
        &mut self,
        source: &CustomData,
        src_indices: &[usize],
        weights: &[f32],
        dst_index: usize,
    ) {
        let layers: Vec<(i32, String, i32)> = self
            .layers
            .iter()
            .map(|l| (l.cd_type, l.name.clone(), l.flag))
            .collect();
        for (cd_type, name, flag) in layers {
            if flag & CD_FLAG_RUNTIME_NOINTERP != 0 {
                continue;
            }
            let Some(src_data) = source.get_layer_named(cd_type, &name).map(|d| d.to_vec())
            else {
                continue;
            };
            let sources: Vec<CdValue> = src_indices
                .iter()
                .map(|&i| {
                    src_data
                        .get(i)
                        .cloned()
                        .unwrap_or_else(|| CdValue::default_for(cd_type))
                })
                .collect();
            let value = interp_value(cd_type, &sources, weights);
            if let Some(dst) = self.get_layer_named_for_write(cd_type, &name) {
                if let Some(slot) = dst.get_mut(dst_index) {
                    *slot = value;
                }
            }
        }
    }

    pub fn swap_corners(&mut self, index: usize, corner_indices: [usize; 4]) {
        let totelem = self.totelem;
        for layer in &mut self.layers {
            if layer.data.is_some() {
                let data = layer.data_mut(totelem);
                if let Some(v) = data.get_mut(index) {
                    swap_corners_value(v, corner_indices);
                }
            }
        }
    }

    pub fn layer_has_math(&self, layer_index: usize) -> bool {
        self.layers
            .get(layer_index)
            .and_then(|l| layer_type_info(l.cd_type))
            .is_some_and(|i| i.has_math)
    }
    pub fn layer_has_interp(&self, layer_index: usize) -> bool {
        self.layers
            .get(layer_index)
            .is_some_and(|l| {
                l.flag & CD_FLAG_RUNTIME_NOINTERP == 0
                    && layer_type_info(l.cd_type).is_some_and(|i| i.has_interp)
            })
    }
    pub fn has_math(&self) -> bool {
        (0..self.layers.len()).any(|i| self.layer_has_math(i))
    }
    pub fn has_interp(&self) -> bool {
        (0..self.layers.len()).any(|i| self.layer_has_interp(i))
    }
    pub fn bmesh_has_free(&self) -> bool {
        self.layers.iter().any(|l| custom_data_layertype_is_dynamic(l.cd_type))
    }

    /// Sanitation pass for data read from files.
    pub fn verify_versions(&mut self) -> bool {
        let mut changed = false;
        for i in 0..self.layers.len() {
            let name = truncate_layer_name(&self.layers[i].name.clone());
            if name != self.layers[i].name {
                self.layers[i].name = name;
                changed = true;
            }
            let before = self.layers[i].name.clone();
            self.set_layer_unique_name(i);
            if self.layers[i].name != before {
                changed = true;
            }
            self.layers[i].flag &= !CD_FLAG_RUNTIME_NOINTERP;
            if self.layers[i].name.starts_with('.') {
                self.layers[i].flag |= CD_FLAG_RUNTIME_NOINTERP;
            }
        }
        self.update_typemap();
        self.update_offsets();
        changed
    }

    /// Layers that would be written to a .blend file (temporary and
    /// runtime layers filtered out).
    pub fn blend_write_prepare(&self) -> Vec<CustomDataLayer> {
        self.layers
            .iter()
            .filter(|l| l.flag & CD_FLAG_TEMPORARY == 0 && l.cd_type != CD_BM_ELEM_PYPTR)
            .cloned()
            .collect()
    }

    // -- external layers -----------------------------------------------------
    pub fn external_add(&mut self, filepath: &str) {
        self.external = Some(CustomDataExternal { filepath: filepath.to_string() });
        for layer in &mut self.layers {
            if matches!(layer.cd_type, CD_MDISPS | CD_GRID_PAINT_MASK) {
                layer.flag |= CD_FLAG_EXTERNAL;
            }
        }
    }
    pub fn external_remove(&mut self) {
        self.external = None;
        for layer in &mut self.layers {
            layer.flag &= !(CD_FLAG_EXTERNAL | CD_FLAG_IN_MEMORY);
        }
    }
    pub fn external_test(&self, cd_type: i32) -> bool {
        self.layers
            .iter()
            .any(|l| l.cd_type == cd_type && l.flag & CD_FLAG_EXTERNAL != 0)
    }
    /// Mark external layers as read into memory (payload loading is
    /// the CDF module's job; values are already owned here).
    pub fn external_read(&mut self, mask: u64) {
        for layer in &mut self.layers {
            if mask & cd_mask(layer.cd_type) != 0 && layer.flag & CD_FLAG_EXTERNAL != 0 {
                layer.flag |= CD_FLAG_IN_MEMORY;
            }
        }
    }
    pub fn external_write(&mut self) -> Option<String> {
        self.external.as_ref().map(|e| e.filepath.clone())
    }
    pub fn external_reload(&mut self, mask: u64) {
        for layer in &mut self.layers {
            if mask & cd_mask(layer.cd_type) != 0 {
                layer.flag &= !CD_FLAG_IN_MEMORY;
            }
        }
        self.external_read(mask);
    }
}

// ---- BMesh-style blocks -----------------------------------------------------

/// One element's worth of layer values, aligned with `layers`.
pub type BMeshBlock = Vec<CdValue>;

#[derive(Clone, Debug, Default)]
pub struct BMeshCopyMap {
    /// (src layer index, dst layer index) pairs.
    pub pairs: Vec<(usize, usize)>,
}

impl CustomData {
    pub fn bmesh_init_pool(&mut self, totelem: usize) {
        self.totelem = totelem;
        self.update_offsets();
    }
    pub fn bmesh_merge_layout(&mut self, source: &CustomData, mask: u64) -> bool {
        self.merge_layout(source, mask)
    }
    pub fn bmesh_alloc_block(&self) -> BMeshBlock {
        self.layers.iter().map(|l| CdValue::default_for(l.cd_type)).collect()
    }
    pub fn bmesh_set_default(&self, block: &mut BMeshBlock) {
        *block = self.bmesh_alloc_block();
    }
    pub fn bmesh_free_block(&self, block: &mut BMeshBlock) {
        self.bmesh_set_default(block);
    }
    pub fn bmesh_copy_map_calc(&self, dst: &CustomData) -> BMeshCopyMap {
        let mut pairs = Vec::new();
        for (src_i, layer) in self.layers.iter().enumerate() {
            if layer.flag & CD_FLAG_NOCOPY != 0 {
                continue;
            }
            let dst_i = dst.get_named_layer_index(layer.cd_type, &layer.name);
            if dst_i >= 0 {
                pairs.push((src_i, dst_i as usize));
            }
        }
        BMeshCopyMap { pairs }
    }
    pub fn bmesh_copy_block(
        &self,
        map: &BMeshCopyMap,
        src_block: &BMeshBlock,
        dst_block: &mut BMeshBlock,
    ) {
        for &(src_i, dst_i) in &map.pairs {
            if let (Some(s), Some(d)) = (src_block.get(src_i), dst_block.get_mut(dst_i)) {
                *d = data_copy_value(s);
            }
        }
    }
    pub fn bmesh_get<'a>(&self, block: &'a BMeshBlock, cd_type: i32) -> Option<&'a CdValue> {
        let idx = self.get_layer_index(cd_type);
        (idx >= 0).then(|| block.get(idx as usize)).flatten()
    }
    pub fn bmesh_get_n<'a>(
        &self,
        block: &'a BMeshBlock,
        cd_type: i32,
        n: usize,
    ) -> Option<&'a CdValue> {
        let idx = self.get_layer_index_n(cd_type, n);
        (idx >= 0).then(|| block.get(idx as usize)).flatten()
    }
    pub fn bmesh_set_n(
        &self,
        block: &mut BMeshBlock,
        cd_type: i32,
        n: usize,
        value: CdValue,
    ) {
        let idx = self.get_layer_index_n(cd_type, n);
        if idx >= 0 {
            if let Some(slot) = block.get_mut(idx as usize) {
                *slot = value;
            }
        }
    }
    /// Interpolate a block from weighted source blocks.
    pub fn bmesh_interp(
        &self,
        dst_block: &mut BMeshBlock,
        src_blocks: &[BMeshBlock],
        weights: &[f32],
    ) {
        for (i, layer) in self.layers.iter().enumerate() {
            if layer.flag & CD_FLAG_RUNTIME_NOINTERP != 0 {
                continue;
            }
            let sources: Vec<CdValue> = src_blocks
                .iter()
                .map(|b| {
                    b.get(i)
                        .cloned()
                        .unwrap_or_else(|| CdValue::default_for(layer.cd_type))
                })
                .collect();
            if let Some(slot) = dst_block.get_mut(i) {
                *slot = interp_value(layer.cd_type, &sources, weights);
            }
        }
    }
}

// ---- data transfer ----------------------------------------------------------

#[derive(Clone, Debug)]
pub struct TransferLayerMap {
    pub cd_type: i32,
    pub src_name: String,
    pub dst_name: String,
    pub mix_mode: i32,
    pub mix_factor: f32,
}

/// Transfer one layer through a remap: each destination element
/// interpolates its weighted sources, then mixes with its value.
/// Normals are renormalised after mixing.
pub fn custom_data_data_transfer(
    remap: &[Vec<(usize, f32)>],
    item: &TransferLayerMap,
    source: &CustomData,
    dest: &mut CustomData,
    mix_weights: Option<&[f32]>,
) {
    let Some(src_data) = source.get_layer_named(item.cd_type, &item.src_name).map(|d| d.to_vec())
    else {
        return;
    };
    let totelem = dest.totelem;
    for (dst_i, entries) in remap.iter().enumerate().take(totelem) {
        let sources: Vec<CdValue> = entries
            .iter()
            .map(|&(i, _)| {
                src_data
                    .get(i)
                    .cloned()
                    .unwrap_or_else(|| CdValue::default_for(item.cd_type))
            })
            .collect();
        let weights: Vec<f32> = entries.iter().map(|&(_, w)| w).collect();
        let interpolated = interp_value(item.cd_type, &sources, &weights);
        let factor = mix_weights
            .and_then(|w| w.get(dst_i).copied())
            .unwrap_or(item.mix_factor);
        if let Some(dst) = dest.get_layer_named_for_write(item.cd_type, &item.dst_name) {
            if let Some(slot) = dst.get_mut(dst_i) {
                data_mix_value(slot, &interpolated, item.mix_mode, factor);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn add_lookup_active_unique() {
        let mut cd = CustomData::new(3);
        cd.add_layer_named(CD_PROP_FLOAT2, "UVMap");
        cd.add_layer_named(CD_PROP_FLOAT2, "UVMap");
        assert_eq!(cd.number_of_layers(CD_PROP_FLOAT2), 2);
        assert_eq!(cd.get_layer_name(CD_PROP_FLOAT2, 1), Some("UVMap.001"));
        cd.set_layer_active(CD_PROP_FLOAT2, 1);
        assert_eq!(cd.get_active_layer_name(CD_PROP_FLOAT2), Some("UVMap.001"));
        assert!(cd.typemap_is_valid());
        assert!(cd.free_layer_named(CD_PROP_FLOAT2, "UVMap.001"));
        assert_eq!(cd.number_of_layers(CD_PROP_FLOAT2), 1);
    }
    #[test]
    fn interp_and_mix() {
        let mut src = CustomData::new(2);
        src.add_layer_named(CD_PROP_FLOAT3, "pos");
        src.get_layer_named_for_write(CD_PROP_FLOAT3, "pos").unwrap()[0] =
            CdValue::Float3([0.0, 0.0, 0.0]);
        src.get_layer_named_for_write(CD_PROP_FLOAT3, "pos").unwrap()[1] =
            CdValue::Float3([2.0, 0.0, 0.0]);
        let mut dst = CustomData::new(1);
        dst.merge_layout(&src, CD_MASK_ALL);
        dst.interp(&src, &[0, 1], &[0.5, 0.5], 0);
        assert_eq!(
            dst.get_layer_named(CD_PROP_FLOAT3, "pos").unwrap()[0],
            CdValue::Float3([1.0, 0.0, 0.0])
        );
    }
    #[test]
    fn masks_and_singleton() {
        assert!(custom_data_layertype_is_singleton(CD_ORIGINDEX));
        assert!(!custom_data_layertype_is_singleton(CD_PROP_FLOAT2));
        assert_eq!(custom_data_layertype_layers_max(CD_MTFACE), MAX_MTFACE);
        assert!(CD_MASK_MESH.vmask & cd_mask(CD_MDEFORMVERT) != 0);
        let mut m = CD_MASK_BAREMESH;
        m.update(&CD_MASK_BAREMESH_ORIGINDEX);
        assert!(m.vmask & cd_mask(CD_ORIGINDEX) != 0);
    }
    #[test]
    fn bmesh_block_copy() {
        let mut cd = CustomData::new(0);
        cd.add_layer_named(CD_PROP_FLOAT, "w");
        let map = cd.bmesh_copy_map_calc(&cd.clone());
        let mut src = cd.bmesh_alloc_block();
        src[0] = CdValue::Float(3.0);
        let mut dst = cd.bmesh_alloc_block();
        cd.bmesh_copy_block(&map, &src, &mut dst);
        assert_eq!(dst[0], CdValue::Float(3.0));
    }
}

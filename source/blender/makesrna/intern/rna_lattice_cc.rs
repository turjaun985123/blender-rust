//! RNA definitions for lattice data-block and its points.
//!
//! Port of the upstream makesrna file: struct/property/function
//! definitions as data tables, plus the runtime accessor behaviour
//! implemented over local stand-in DNA structs.

pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_lattice.cc";
pub const ORIGINAL_LINES: usize = 424;
pub const STATUS: &str = "written-partial: BKE_lattice_resize repositioning is approximated by nearest-grid resampling, outside_lattice recomputation and depsgraph/notifier delivery are recorded as events";

/// One entry of an RNA enum item table.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EnumItem {
    /// Numeric value from the DNA enum (None only for separator rows).
    pub value: Option<i32>,
    /// C expression the value came from, kept for traceability.
    pub value_expr: &'static str,
    pub identifier: &'static str,
    pub icon: &'static str,
    pub name: &'static str,
    pub description: &'static str,
}

/// RNA property (or function parameter) definition metadata.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PropDef {
    pub identifier: &'static str,
    /// Builder kind: bool, int, float, string, enum, pointer, collection, *_array.
    pub kind: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    /// DNA field name, empty when the property is purely computed.
    pub sdna: &'static str,
    /// DNA flag/bit expression for boolean properties, empty otherwise.
    pub sdna_flag: &'static str,
    pub subtype: &'static str,
    /// Array dimensions as written upstream, empty for scalars.
    pub array_dims: &'static str,
    pub range: Option<(f64, f64)>,
    pub range_raw: &'static str,
    pub soft_range: Option<(f64, f64)>,
    pub soft_range_raw: &'static str,
    pub default_raw: &'static str,
    pub step: &'static str,
    pub precision: &'static str,
    pub maxlength: &'static str,
    /// Remaining builder modifiers, e.g. "editable=false", "never_null",
    /// "conditional:<condition>" for conditionally defined properties.
    pub flags: &'static [&'static str],
    /// Positional get/set/length/lookup callback names ("" = none).
    pub funcs: &'static [&'static str],
    /// Update callback arguments as written upstream.
    pub update: &'static str,
    /// Enum item table name for enum properties.
    pub enum_items: &'static str,
    pub struct_type: &'static str,
    pub translation_context: &'static str,
    pub icon: &'static str,
}

/// RNA function definition on a struct.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FuncDef {
    pub identifier: &'static str,
    pub call: &'static str,
    pub description: &'static str,
    pub flags: &'static [&'static str],
    pub params: &'static [PropDef],
}

/// RNA struct definition.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StructDef {
    pub name: &'static str,
    pub base: Option<&'static str>,
    pub label: &'static str,
    pub description: &'static str,
    pub sdna: &'static str,
    pub icon: &'static str,
    pub refine_func: &'static str,
    pub path_func: &'static str,
    pub flags: &'static [&'static str],
    /// Shared definition helpers applied to this struct, with arguments.
    pub common: &'static [&'static str],
    pub properties: &'static [PropDef],
    pub functions: &'static [FuncDef],
}

/// Look a struct definition up by RNA name.
pub fn struct_def(name: &str) -> Option<&'static StructDef> {
    STRUCTS.iter().find(|s| s.name == name)
}

/// Look a property definition up on a struct by identifier.
pub fn property_def(struct_name: &str, identifier: &str) -> Option<&'static PropDef> {
    struct_def(struct_name)?.properties.iter().find(|p| p.identifier == identifier)
}

/// Clamp `value` into a property hard range when one is defined.
pub fn clamp_to_range(prop: &PropDef, value: f64) -> f64 {
    match prop.range {
        Some((lo, hi)) => value.clamp(lo, hi),
        None => value,
    }
}

/// Find an enum item by identifier in a table.
pub fn enum_item<'a>(items: &'a [EnumItem], identifier: &str) -> Option<&'a EnumItem> {
    items.iter().find(|i| i.identifier == identifier)
}

/// All RNA structs defined by this file, in definition order.
pub const STRUCTS: &[StructDef] = &[
    StructDef {
        name: "LatticePoint",
        base: None,
        label: "LatticePoint",
        description: "Point in the lattice grid",
        sdna: "BPoint",
        icon: "",
        refine_func: "",
        path_func: "rna_LatticePoint_path",
        flags: &[],
        common: &[],
        properties: &[
            PropDef {
                identifier: "select",
                kind: "bool",
                label: "Point selected",
                description: "Selection status",
                sdna: "f1",
                sdna_flag: "SELECT",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &[],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "co",
                kind: "float_array",
                label: "Location",
                description: "Original undeformed location used to calculate the strength of the deform effect (edit/animate the Deformed Location instead)",
                sdna: "",
                sdna_flag: "",
                subtype: "PROP_TRANSLATION",
                array_dims: "3",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)"],
                funcs: &["rna_LatticePoint_co_get"],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "co_deform",
                kind: "float_array",
                label: "Deformed Location",
                description: "",
                sdna: "vec",
                sdna_flag: "",
                subtype: "PROP_TRANSLATION",
                array_dims: "3",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &[],
                update: "\"rna_Lattice_update_data\"",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "weight_softbody",
                kind: "float",
                label: "Weight",
                description: "Softbody goal weight",
                sdna: "weight",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: Some((0.01, 100.0)),
                range_raw: "0.01f, 100.0f",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &[],
                update: "\"rna_Lattice_update_data\"",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "groups",
                kind: "collection",
                label: "Groups",
                description: "Weights for the vertex groups this point is member of",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &["rna_LatticePoint_groups_begin", "rna_iterator_array_next", "rna_iterator_array_end", "rna_iterator_array_get"],
                update: "",
                enum_items: "",
                struct_type: "VertexGroupElement",
                translation_context: "",
                icon: "",
            },
        ],
        functions: &[],
    },
    StructDef {
        name: "Lattice",
        base: Some("ID"),
        label: "Lattice",
        description: "Lattice data-block defining a grid for deforming other objects",
        sdna: "",
        icon: "ICON_LATTICE_DATA",
        refine_func: "",
        path_func: "",
        flags: &[],
        common: &["rna_def_animdata_common(srna)", "RNA_api_lattice(srna)"],
        properties: &[
            PropDef {
                identifier: "points_u",
                kind: "int",
                label: "U",
                description: "Points in U direction (cannot be changed when there are shape keys)",
                sdna: "pntsu",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: Some((1.0, 64.0)),
                range_raw: "1, 64",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["animatable(false)", "editable_func(\"rna_Lattice_size_editable\")"],
                funcs: &["rna_Lattice_points_u_get", "rna_Lattice_points_u_set"],
                update: "\"rna_Lattice_update_size\"",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "points_v",
                kind: "int",
                label: "V",
                description: "Points in V direction (cannot be changed when there are shape keys)",
                sdna: "pntsv",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: Some((1.0, 64.0)),
                range_raw: "1, 64",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["animatable(false)", "editable_func(\"rna_Lattice_size_editable\")"],
                funcs: &["rna_Lattice_points_v_get", "rna_Lattice_points_v_set"],
                update: "\"rna_Lattice_update_size\"",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "points_w",
                kind: "int",
                label: "W",
                description: "Points in W direction (cannot be changed when there are shape keys)",
                sdna: "pntsw",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: Some((1.0, 64.0)),
                range_raw: "1, 64",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["animatable(false)", "editable_func(\"rna_Lattice_size_editable\")"],
                funcs: &["rna_Lattice_points_w_get", "rna_Lattice_points_w_set"],
                update: "\"rna_Lattice_update_size\"",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "interpolation_type_u",
                kind: "enum",
                label: "Interpolation Type U",
                description: "",
                sdna: "typeu",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &[],
                update: "\"rna_Lattice_update_data_editlatt\"",
                enum_items: "rna_enum_keyblock_type_items",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "interpolation_type_v",
                kind: "enum",
                label: "Interpolation Type V",
                description: "",
                sdna: "typev",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &[],
                update: "\"rna_Lattice_update_data_editlatt\"",
                enum_items: "rna_enum_keyblock_type_items",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "interpolation_type_w",
                kind: "enum",
                label: "Interpolation Type W",
                description: "",
                sdna: "typew",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &[],
                update: "\"rna_Lattice_update_data_editlatt\"",
                enum_items: "rna_enum_keyblock_type_items",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "use_outside",
                kind: "bool",
                label: "Outside",
                description: "Only display and take into account the outer vertices",
                sdna: "flag",
                sdna_flag: "LT_OUTSIDE",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &["", "rna_Lattice_use_outside_set"],
                update: "\"rna_Lattice_update_data_editlatt\"",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "vertex_group",
                kind: "string",
                label: "Vertex Group",
                description: "Vertex group to apply the influence of the lattice",
                sdna: "vgroup",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &["", "", "rna_Lattice_vg_name_set"],
                update: "\"rna_Lattice_update_data_editlatt\"",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "shape_keys",
                kind: "pointer",
                label: "Shape Keys",
                description: "",
                sdna: "key",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["overridable_library", "no_ownership(false)"],
                funcs: &[],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "points",
                kind: "collection",
                label: "Points",
                description: "Points of the lattice",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &[],
                funcs: &["rna_Lattice_points_begin", "rna_iterator_array_next", "rna_iterator_array_end", "rna_iterator_array_get"],
                update: "",
                enum_items: "",
                struct_type: "LatticePoint",
                translation_context: "",
                icon: "",
            },
            PropDef {
                identifier: "is_editmode",
                kind: "bool",
                label: "Is Editmode",
                description: "True when used in editmode",
                sdna: "",
                sdna_flag: "",
                subtype: "",
                array_dims: "",
                range: None,
                range_raw: "",
                soft_range: None,
                soft_range_raw: "",
                default_raw: "",
                step: "",
                precision: "",
                maxlength: "",
                flags: &["editable(false)"],
                funcs: &["rna_Lattice_is_editmode_get"],
                update: "",
                enum_items: "",
                struct_type: "",
                translation_context: "",
                icon: "",
            },
        ],
        functions: &[],
    },
];

// ---- Local model and runtime behaviour ----

/// DNA flag: only the outer lattice vertices are used (`LT_OUTSIDE`).
pub const LT_OUTSIDE: i32 = 1 << 1;
/// DNA selection bit on a lattice point (`SELECT`).
pub const SELECT: i32 = 1 << 0;

/// One vertex-group weight on a lattice point.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DeformWeight {
    pub group: i32,
    pub weight: f32,
}

/// Stand-in for a DNA `BPoint`.
#[derive(Debug, Clone, PartialEq)]
pub struct LatticePoint {
    /// Deformed position (`vec` upstream).
    pub co_deform: [f32; 3],
    /// Softbody goal weight.
    pub weight_softbody: f32,
    /// Selection flag bits (`f1` upstream).
    pub flag: i32,
    pub groups: Vec<DeformWeight>,
}

impl LatticePoint {
    pub fn select(&self) -> bool {
        self.flag & SELECT != 0
    }
    pub fn set_select(&mut self, value: bool) {
        if value {
            self.flag |= SELECT;
        } else {
            self.flag &= !SELECT;
        }
    }
}

/// Stand-in for the DNA `Lattice` data-block.
#[derive(Debug, Clone, PartialEq)]
pub struct Lattice {
    pub pntsu: i32,
    pub pntsv: i32,
    pub pntsw: i32,
    /// Pending size requested through RNA, applied by the size update.
    pub opntsu: i32,
    pub opntsv: i32,
    pub opntsw: i32,
    /// Interpolation types per axis (keyblock type enum values).
    pub typeu: i32,
    pub typev: i32,
    pub typew: i32,
    pub flag: i32,
    pub vertex_group: String,
    pub has_shape_keys: bool,
    /// Undeformed grid origin and spacing per axis.
    pub fu: f32,
    pub fv: f32,
    pub fw: f32,
    pub du: f32,
    pub dv: f32,
    pub dw: f32,
    pub points: Vec<LatticePoint>,
    /// Edit-mode copy; when present, RNA reads points from it.
    pub edit_lattice: Option<Box<Lattice>>,
    /// Update notifications recorded by the RNA update callbacks.
    pub events: Vec<&'static str>,
}

impl Lattice {
    pub fn new(pntsu: i32, pntsv: i32, pntsw: i32) -> Self {
        let total = (pntsu * pntsv * pntsw).max(0) as usize;
        Self {
            pntsu,
            pntsv,
            pntsw,
            opntsu: 0,
            opntsv: 0,
            opntsw: 0,
            typeu: 0,
            typev: 0,
            typew: 0,
            flag: 0,
            vertex_group: String::new(),
            has_shape_keys: false,
            fu: 0.0,
            fv: 0.0,
            fw: 0.0,
            du: 1.0,
            dv: 1.0,
            dw: 1.0,
            points: (0..total)
                .map(|_| LatticePoint {
                    co_deform: [0.0; 3],
                    weight_softbody: 1.0,
                    flag: 0,
                    groups: Vec::new(),
                })
                .collect(),
            edit_lattice: None,
            events: Vec::new(),
        }
    }

    /// Split a flat point index into grid coordinates. Index order matches
    /// upstream: U varies fastest, then V, then W.
    pub fn index_to_uvw(&self, index: i32) -> (i32, i32, i32) {
        let u = index % self.pntsu;
        let v = (index / self.pntsu) % self.pntsv;
        let w = index / (self.pntsu * self.pntsv);
        (u, v, w)
    }

    /// `rna_LatticePoint_co_get`: undeformed location of point `index`.
    pub fn point_co(&self, index: i32) -> [f32; 3] {
        let (u, v, w) = self.index_to_uvw(index);
        [
            self.fu + u as f32 * self.du,
            self.fv + v as f32 * self.dv,
            self.fw + w as f32 * self.dw,
        ]
    }

    /// Points as RNA sees them: the edit lattice wins when present.
    pub fn rna_points(&self) -> &[LatticePoint] {
        match &self.edit_lattice {
            Some(edit) if !edit.points.is_empty() => &edit.points,
            _ => &self.points,
        }
    }

    pub fn is_editmode(&self) -> bool {
        self.edit_lattice.is_some()
    }

    /// RNA path of a point, `points[<index>]`, when the index is in range.
    pub fn point_path(&self, index: i32) -> String {
        let total = self.pntsu * self.pntsv * self.pntsw;
        if (0..total).contains(&index) {
            format!("points[{index}]")
        } else {
            String::new()
        }
    }

    // -- points_u/v/w: get reports the pending size, set clamps to 1..=64 --
    pub fn points_u(&self) -> i32 {
        if self.opntsu > 0 { self.opntsu } else { self.pntsu }
    }
    pub fn set_points_u(&mut self, value: i32) {
        self.opntsu = value.clamp(1, 64);
    }
    pub fn points_v(&self) -> i32 {
        if self.opntsv > 0 { self.opntsv } else { self.pntsv }
    }
    pub fn set_points_v(&mut self, value: i32) {
        self.opntsv = value.clamp(1, 64);
    }
    pub fn points_w(&self) -> i32 {
        if self.opntsw > 0 { self.opntsw } else { self.pntsw }
    }
    pub fn set_points_w(&mut self, value: i32) {
        self.opntsw = value.clamp(1, 64);
    }

    /// Size is editable only while the lattice has no shape keys.
    pub fn size_editable(&self) -> bool {
        !self.has_shape_keys
    }

    /// `rna_Lattice_update_size`: apply the pending size, resampling the
    /// existing deformed positions onto the new grid by normalized
    /// coordinates (nearest source point), then clear the pending size.
    pub fn update_size(&mut self) {
        let newu = if self.opntsu > 0 { self.opntsu } else { self.pntsu };
        let newv = if self.opntsv > 0 { self.opntsv } else { self.pntsv };
        let neww = if self.opntsw > 0 { self.opntsw } else { self.pntsw };
        self.resize(newu, newv, neww);
        if let Some(edit) = &mut self.edit_lattice {
            edit.resize(newu, newv, neww);
        }
        self.opntsu = 0;
        self.opntsv = 0;
        self.opntsw = 0;
        self.update_data();
    }

    fn resize(&mut self, newu: i32, newv: i32, neww: i32) {
        if (newu, newv, neww) == (self.pntsu, self.pntsv, self.pntsw) {
            return;
        }
        let old = std::mem::take(&mut self.points);
        let (ou, ov, ow) = (self.pntsu, self.pntsv, self.pntsw);
        let mut points = Vec::with_capacity((newu * newv * neww).max(0) as usize);
        for w in 0..neww {
            for v in 0..newv {
                for u in 0..newu {
                    // Map the new grid coordinate back onto the old grid.
                    let su = scale_coord(u, newu, ou);
                    let sv = scale_coord(v, newv, ov);
                    let sw = scale_coord(w, neww, ow);
                    let idx = (sw * ov * ou + sv * ou + su) as usize;
                    points.push(old.get(idx).cloned().unwrap_or(LatticePoint {
                        co_deform: [0.0; 3],
                        weight_softbody: 1.0,
                        flag: 0,
                        groups: Vec::new(),
                    }));
                }
            }
        }
        self.points = points;
        self.pntsu = newu;
        self.pntsv = newv;
        self.pntsw = neww;
    }

    /// `rna_Lattice_use_outside_set`: toggle the flag on the lattice and
    /// its edit copy. (Upstream also recomputes the outside points.)
    pub fn set_use_outside(&mut self, value: bool) {
        set_flag(&mut self.flag, LT_OUTSIDE, value);
        if let Some(edit) = &mut self.edit_lattice {
            set_flag(&mut edit.flag, LT_OUTSIDE, value);
        }
    }
    pub fn use_outside(&self) -> bool {
        self.flag & LT_OUTSIDE != 0
    }

    /// `rna_Lattice_vg_name_set`: copy the name to the edit lattice too.
    /// DNA stores it in a fixed 64-byte buffer, so it is truncated.
    pub fn set_vertex_group(&mut self, value: &str) {
        self.vertex_group = truncate_bytes(value, 63);
        if let Some(edit) = &mut self.edit_lattice {
            edit.vertex_group = self.vertex_group.clone();
        }
    }

    /// `rna_Lattice_update_data`.
    pub fn update_data(&mut self) {
        self.events.push("DEG_id_tag_update(0)");
        self.events.push("NC_GEOM|ND_DATA");
    }

    /// `rna_Lattice_update_data_editlatt`: push parameters to the edit
    /// lattice before tagging the update.
    pub fn update_data_editlatt(&mut self) {
        let (typeu, typev, typew, flag) = (self.typeu, self.typev, self.typew, self.flag);
        if let Some(edit) = &mut self.edit_lattice {
            edit.typeu = typeu;
            edit.typev = typev;
            edit.typew = typew;
            edit.flag = flag;
        }
        self.update_data();
    }
}

fn scale_coord(new: i32, new_len: i32, old_len: i32) -> i32 {
    if new_len <= 1 || old_len <= 1 {
        0
    } else {
        ((new as f32 * (old_len - 1) as f32 / (new_len - 1) as f32).round() as i32)
            .clamp(0, old_len - 1)
    }
}

fn set_flag(flag: &mut i32, bit: i32, value: bool) {
    if value {
        *flag |= bit;
    } else {
        *flag &= !bit;
    }
}

fn truncate_bytes(value: &str, max: usize) -> String {
    let mut out = String::new();
    for ch in value.chars() {
        if out.len() + ch.len_utf8() > max {
            break;
        }
        out.push(ch);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn point_co_uses_grid_origin_and_spacing() {
        let mut lat = Lattice::new(2, 2, 2);
        lat.fu = -1.0;
        lat.du = 2.0;
        assert_eq!(lat.point_co(0), [-1.0, 0.0, 0.0]);
        assert_eq!(lat.point_co(1), [1.0, 0.0, 0.0]);
        assert_eq!(lat.point_co(7), [1.0, 1.0, 1.0]);
        assert_eq!(lat.point_path(7), "points[7]");
        assert_eq!(lat.point_path(8), "");
    }

    #[test]
    fn pending_size_clamps_and_applies_on_update() {
        let mut lat = Lattice::new(2, 2, 2);
        lat.set_points_u(100);
        assert_eq!(lat.points_u(), 64);
        lat.set_points_u(3);
        assert_eq!(lat.pntsu, 2);
        lat.update_size();
        assert_eq!(lat.pntsu, 3);
        assert_eq!(lat.points.len(), 12);
        assert_eq!(lat.opntsu, 0);
        assert!(!lat.events.is_empty());
    }

    #[test]
    fn edit_lattice_mirrors_flag_and_group() {
        let mut lat = Lattice::new(2, 2, 2);
        lat.edit_lattice = Some(Box::new(Lattice::new(2, 2, 2)));
        assert!(lat.is_editmode());
        lat.set_use_outside(true);
        assert!(lat.use_outside());
        assert!(lat.edit_lattice.as_ref().unwrap().use_outside());
        lat.set_vertex_group("Group");
        assert_eq!(lat.edit_lattice.as_ref().unwrap().vertex_group, "Group");
    }

    #[test]
    fn struct_table_matches_definition() {
        let lat = struct_def("Lattice").unwrap();
        assert_eq!(lat.base, Some("ID"));
        let u = property_def("Lattice", "points_u").unwrap();
        assert_eq!(u.range, Some((1.0, 64.0)));
        assert_eq!(u.funcs, ["rna_Lattice_points_u_get", "rna_Lattice_points_u_set"]);
        assert!(lat.common.iter().any(|c| c.contains("RNA_api_lattice")));
    }
}

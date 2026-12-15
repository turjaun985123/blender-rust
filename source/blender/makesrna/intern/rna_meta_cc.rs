//! Rust port of the RNA definitions for metaballs: the `MetaElement`,
//! `MetaBallElements` and `MetaBall` structs, their property metadata,
//! and the runtime callbacks behind them (texture-space accessors,
//! update/redraw notifiers, element collection new/remove/clear,
//! edit-mode query and element path construction).
//!
//! Behaviour is implemented over local stand-in DNA types. Element
//! creation reproduces the kernel defaults per element type; the
//! update callback reproduces the family property copy (same basis
//! name, resolution/threshold/update-method pushed to siblings) that
//! the kernel performs for metaballs with users, and the importer
//! shortcut of skipping all tagging when the data-block has no users.
//! Depsgraph tags and window-manager notifiers are recorded on the
//! stand-in rather than delivered; material slots, animation data and
//! the `transform`/`update_gpu_tag` functions (registered from
//! `rna_meta_api.cc`) are metadata-only here. Omissions are named in
//! [`STATUS`].

pub const ORIGINAL_PATH: &str = "source/blender/makesrna/intern/rna_meta.cc";
pub const ORIGINAL_LINES: u32 = 451;
pub const STATUS: &str = "written-partial: MetaElement/MetaBallElements/MetaBall struct+property+function metadata, enum tables and runtime callbacks (texspace get/set/editable, update/redraw/rotation, elements new/remove/clear, is_editmode, element path, family property copy) ported over local stand-ins; omitted live-kernel effects: DEG_id_tag_update/WM notifiers reaching a real depsgraph/window manager (recorded on the stand-in), BKE_mball_properties_copy object-list walk (modelled as basis-name family copy over a slice), materials IDMaterials collection and animdata_common (defined in rna_ID.cc / rna_animdata.cc), RNA_api_meta functions (rna_meta_api.cc), translation contexts beyond the recorded identifier";

// ---------------------------------------------------------------------------
// Constants verified against DNA_meta_types.h / DNA_ID.h / WM_types.hh.
// ---------------------------------------------------------------------------

/// `eMetaElem_Type` (deprecated tube variants 1..=3 are not exposed).
pub const MB_BALL: i16 = 0;
pub const MB_TUBE: i16 = 4;
pub const MB_PLANE: i16 = 5;
pub const MB_ELLIPSOID: i16 = 6;
pub const MB_CUBE: i16 = 7;

/// `eMetaElem_Flag` bits.
pub const MB_SELECT: i16 = 1 << 0;
pub const MB_NEGATIVE: i16 = 1 << 1;
pub const MB_HIDE: i16 = 1 << 3;
pub const MB_SCALE_RAD: i16 = 1 << 4;

/// `eMetaBall_Flag`: the whole field is the update-method enum.
pub const MB_UPDATE_ALWAYS: i8 = 0;
pub const MB_UPDATE_HALFRES: i8 = 1;
pub const MB_UPDATE_FAST: i8 = 2;
pub const MB_UPDATE_NEVER: i8 = 3;

/// `eMetaBall_TexSpaceFlag`.
pub const MB_TEXSPACE_FLAG_AUTO: i8 = 1 << 0;

/// Depsgraph / notifier codes used by the callbacks.
pub const ID_RECALC_SYNC_TO_EVAL: i32 = 1 << 13;
pub const NC_GEOM: u32 = 17 << 24;
pub const ND_DATA: u32 = 91 << 16;
/// RNA editable flag returned by the texspace editable callback
/// (`PROP_EDITABLE`); the callback returns 0 when auto-texspace is on.
pub const PROP_EDITABLE: i32 = 1 << 4;

// ---------------------------------------------------------------------------
// Enum item tables. Icon names are recorded as identifiers; the numeric
// icon ids live in the UI icon table, outside this file.
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EnumItem {
    pub value: i32,
    pub identifier: &'static str,
    pub icon: &'static str,
    pub label: &'static str,
    pub description: &'static str,
}

/// `rna_enum_metaelem_type_items` (defined in rna_object.cc, shared).
/// Note the ellipsoid identifier really is spelled "ELLIPSOID".
pub const META_ELEM_TYPE_ITEMS: &[EnumItem] = &[
    EnumItem { value: MB_BALL as i32, identifier: "BALL", icon: "ICON_META_BALL", label: "Ball", description: "" },
    EnumItem { value: MB_TUBE as i32, identifier: "CAPSULE", icon: "ICON_META_CAPSULE", label: "Capsule", description: "" },
    EnumItem { value: MB_PLANE as i32, identifier: "PLANE", icon: "ICON_META_PLANE", label: "Plane", description: "" },
    EnumItem { value: MB_ELLIPSOID as i32, identifier: "ELLIPSOID", icon: "ICON_META_ELLIPSOID", label: "Ellipsoid", description: "" },
    EnumItem { value: MB_CUBE as i32, identifier: "CUBE", icon: "ICON_META_CUBE", label: "Cube", description: "" },
];

/// The local `prop_update_items` table for `MetaBall.update_method`.
pub const UPDATE_METHOD_ITEMS: &[EnumItem] = &[
    EnumItem { value: MB_UPDATE_ALWAYS as i32, identifier: "UPDATE_ALWAYS", icon: "", label: "Always", description: "While editing, update metaball always" },
    EnumItem { value: MB_UPDATE_HALFRES as i32, identifier: "HALFRES", icon: "", label: "Half", description: "While editing, update metaball in half resolution" },
    EnumItem { value: MB_UPDATE_FAST as i32, identifier: "FAST", icon: "", label: "Fast", description: "While editing, update metaball without polygonization" },
    EnumItem { value: MB_UPDATE_NEVER as i32, identifier: "NEVER", icon: "", label: "Never", description: "While editing, don't update metaball at all" },
];

pub fn enum_identifier(items: &[EnumItem], value: i32) -> Option<&'static str> {
    items.iter().find(|i| i.value == value).map(|i| i.identifier)
}

pub fn enum_value(items: &[EnumItem], identifier: &str) -> Option<i32> {
    items.iter().find(|i| i.identifier == identifier).map(|i| i.value)
}

// ---------------------------------------------------------------------------
// Local stand-in DNA types.
// ---------------------------------------------------------------------------

/// Stand-in for `MetaElem`. `id` is a stable identity used where the
/// C++ code compares element pointers (remove, path, active element).
#[derive(Clone, Debug, PartialEq)]
pub struct MetaElem {
    pub id: u64,
    pub elem_type: i16,
    pub flag: i16,
    pub co: [f32; 3],
    /// Orientation quaternion `(w, x, y, z)`.
    pub quat: [f32; 4],
    pub exp: [f32; 3],
    pub rad: f32,
    pub stiffness: f32,
}

impl MetaElem {
    /// Kernel element-creation defaults for a type: unit quaternion,
    /// radius and stiffness 2, scale-radius flag set, unit dimensions
    /// except the ellipsoid's (1.2, 0.8, 1.0). Unknown/deprecated types
    /// keep the ball type value and zero dimensions, as upstream.
    pub fn new(id: u64, elem_type: i16) -> Self {
        let mut elem = Self {
            id,
            elem_type: MB_BALL,
            flag: MB_SCALE_RAD,
            co: [0.0; 3],
            quat: [1.0, 0.0, 0.0, 0.0],
            exp: [0.0; 3],
            rad: 2.0,
            stiffness: 2.0,
        };
        match elem_type {
            MB_BALL | MB_TUBE | MB_PLANE | MB_CUBE => {
                elem.elem_type = elem_type;
                elem.exp = [1.0; 3];
            }
            MB_ELLIPSOID => {
                elem.elem_type = MB_ELLIPSOID;
                elem.exp = [1.2, 0.8, 1.0];
            }
            _ => {}
        }
        elem
    }

    pub fn flag_get(&self, bit: i16) -> bool {
        self.flag & bit != 0
    }

    pub fn flag_set(&mut self, bit: i16, value: bool) {
        if value {
            self.flag |= bit;
        } else {
            self.flag &= !bit;
        }
    }

    /// `use_scale_stiffness` is the inverse of the `MB_SCALE_RAD` bit.
    pub fn use_scale_stiffness(&self) -> bool {
        !self.flag_get(MB_SCALE_RAD)
    }

    pub fn set_use_scale_stiffness(&mut self, value: bool) {
        self.flag_set(MB_SCALE_RAD, !value);
    }
}

/// Stand-in for the `MetaBall` data-block.
#[derive(Clone, Debug, PartialEq)]
pub struct MetaBall {
    /// ID name without the two type bytes (e.g. `"Meta.001"`).
    pub name: String,
    pub users: i32,
    pub elems: Vec<MetaElem>,
    /// Edit-mode element list (element ids); `Some` means edit mode.
    pub editelems: Option<Vec<u64>>,
    /// Active (last selected) element id.
    pub lastelem: Option<u64>,
    /// Update-method enum stored in the flag field.
    pub flag: i8,
    pub texspace_flag: i8,
    pub texspace_location: [f32; 3],
    pub texspace_size: [f32; 3],
    pub wiresize: f32,
    pub rendersize: f32,
    pub thresh: f32,
    /// Material slot names (`mat`/`totcol`); `None` is an empty slot.
    pub materials: Vec<Option<String>>,
    next_elem_id: u64,
    /// Depsgraph tags issued by callbacks, in order.
    pub deg_tags: Vec<i32>,
    /// Window-manager notifier codes issued by callbacks, in order.
    pub notifiers: Vec<u32>,
}

impl Default for MetaBall {
    fn default() -> Self {
        // DNA defaults: auto texspace, unit texspace size, viewport
        // resolution 0.4, render resolution 0.2, threshold 0.6.
        Self {
            name: String::new(),
            users: 0,
            elems: Vec::new(),
            editelems: None,
            lastelem: None,
            flag: MB_UPDATE_ALWAYS,
            texspace_flag: MB_TEXSPACE_FLAG_AUTO,
            texspace_location: [0.0; 3],
            texspace_size: [1.0; 3],
            wiresize: 0.4,
            rendersize: 0.2,
            thresh: 0.6,
            materials: Vec::new(),
            next_elem_id: 1,
            deg_tags: Vec::new(),
            notifiers: Vec::new(),
        }
    }
}

impl MetaBall {
    pub fn new(name: &str, users: i32) -> Self {
        Self { name: name.to_string(), users, ..Default::default() }
    }

    fn alloc_elem_id(&mut self) -> u64 {
        let id = self.next_elem_id;
        self.next_elem_id += 1;
        id
    }

    pub fn elem(&self, id: u64) -> Option<&MetaElem> {
        self.elems.iter().find(|e| e.id == id)
    }

    pub fn elem_mut(&mut self, id: u64) -> Option<&mut MetaElem> {
        self.elems.iter_mut().find(|e| e.id == id)
    }

    /// Basis name: the ID name with a trailing `.NNN` number stripped.
    /// Metaballs sharing a basis name form one family.
    pub fn basis_name(&self) -> &str {
        split_name_number(&self.name).0
    }
}

/// Split `"Meta.001"` into `("Meta", 1)`; names without a numeric
/// suffix keep the whole string and number 0.
pub fn split_name_number(name: &str) -> (&str, i32) {
    if let Some(dot) = name.rfind('.') {
        let suffix = &name[dot + 1..];
        if !suffix.is_empty() && suffix.bytes().all(|b| b.is_ascii_digit()) {
            if let Ok(n) = suffix.parse::<i32>() {
                return (&name[..dot], n);
            }
        }
    }
    (name, 0)
}

fn normalize_quat(q: &mut [f32; 4]) {
    let len = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3]).sqrt();
    if len > 0.0 {
        for c in q.iter_mut() {
            *c /= len;
        }
    }
}

// ---------------------------------------------------------------------------
// Runtime callbacks.
// ---------------------------------------------------------------------------

/// Texture-space properties are editable only when auto-texspace is off.
pub fn rna_meta_texspace_editable(mb: &MetaBall) -> i32 {
    if mb.texspace_flag & MB_TEXSPACE_FLAG_AUTO != 0 {
        0
    } else {
        PROP_EDITABLE
    }
}

pub fn rna_meta_texspace_location_get(mb: &MetaBall) -> [f32; 3] {
    mb.texspace_location
}

pub fn rna_meta_texspace_location_set(mb: &mut MetaBall, values: [f32; 3]) {
    mb.texspace_location = values;
}

pub fn rna_meta_texspace_size_get(mb: &MetaBall) -> [f32; 3] {
    mb.texspace_size
}

pub fn rna_meta_texspace_size_set(mb: &mut MetaBall, values: [f32; 3]) {
    mb.texspace_size = values;
}

/// Redraw-only update: sync-to-eval tag plus a geometry/data notifier.
/// Unlike the data update this runs regardless of user count.
pub fn rna_metaball_redraw_data(mb: &mut MetaBall) {
    mb.deg_tags.push(ID_RECALC_SYNC_TO_EVAL);
    mb.notifiers.push(NC_GEOM | ND_DATA);
}

/// Copy the shared display properties from `src` to every other member
/// of its basis-name family in `family`, tagging each recipient.
/// Returns how many siblings were updated.
pub fn mball_properties_copy(family: &mut [MetaBall], src_index: usize) -> usize {
    let (basis, wiresize, rendersize, thresh, flag) = {
        let src = &family[src_index];
        (
            src.basis_name().to_string(),
            src.wiresize,
            src.rendersize,
            src.thresh,
            src.flag,
        )
    };
    let mut copied = 0;
    for (i, mb) in family.iter_mut().enumerate() {
        if i == src_index || mb.basis_name() != basis {
            continue;
        }
        mb.wiresize = wiresize;
        mb.rendersize = rendersize;
        mb.thresh = thresh;
        mb.flag = flag;
        mb.deg_tags.push(0);
        copied += 1;
    }
    copied
}

/// Main data update. With no users (typical during import) everything
/// is skipped. Otherwise family properties are copied out, then the
/// data-block is tagged and a geometry/data notifier sent.
/// `family`/`src_index` locate this metaball among its siblings; pass
/// an empty family when there is no sibling context.
pub fn rna_metaball_update_data(mb: &mut MetaBall, family: &mut [MetaBall], src_index: usize) {
    if mb.users <= 0 {
        return;
    }
    if !family.is_empty() {
        mball_properties_copy(family, src_index);
    }
    mb.deg_tags.push(0);
    mb.notifiers.push(NC_GEOM | ND_DATA);
}

/// Rotation update: normalise the element quaternion first, then run
/// the regular data update.
pub fn rna_metaball_update_rotation(
    mb: &mut MetaBall,
    elem_id: u64,
    family: &mut [MetaBall],
    src_index: usize,
) {
    if let Some(elem) = mb.elem_mut(elem_id) {
        normalize_quat(&mut elem.quat);
    }
    rna_metaball_update_data(mb, family, src_index);
}

/// `elements.new(type)`: append an element with kernel defaults and,
/// when the data-block has users, tag + notify. Returns the new id.
pub fn rna_metaball_elements_new(mb: &mut MetaBall, elem_type: i16) -> u64 {
    let id = mb.alloc_elem_id();
    mb.elems.push(MetaElem::new(id, elem_type));
    if mb.users > 0 {
        mb.deg_tags.push(0);
        mb.notifiers.push(NC_GEOM | ND_DATA);
    }
    id
}

/// `elements.remove(element)`: error (with the upstream wording) when
/// the element is not in this metaball; otherwise remove it and, when
/// the data-block has users, tag + notify.
pub fn rna_metaball_elements_remove(mb: &mut MetaBall, elem_id: u64) -> Result<(), String> {
    let Some(pos) = mb.elems.iter().position(|e| e.id == elem_id) else {
        return Err(format!(
            "Metaball '{}' does not contain spline given",
            mb.name
        ));
    };
    mb.elems.remove(pos);
    if mb.users > 0 {
        mb.deg_tags.push(0);
        mb.notifiers.push(NC_GEOM | ND_DATA);
    }
    Ok(())
}

/// `elements.clear()`: drop all elements; tag + notify if used.
pub fn rna_metaball_elements_clear(mb: &mut MetaBall) {
    mb.elems.clear();
    if mb.users > 0 {
        mb.deg_tags.push(0);
        mb.notifiers.push(NC_GEOM | ND_DATA);
    }
}

/// `is_editmode`: true while an edit element list exists.
pub fn rna_meta_is_editmode_get(mb: &MetaBall) -> bool {
    mb.editelems.is_some()
}

/// RNA path of an element: index in the edit list when present there,
/// else index in the regular list, else no path.
pub fn rna_metaelement_path(mb: &MetaBall, elem_id: u64) -> Option<String> {
    if let Some(edit) = &mb.editelems {
        if let Some(index) = edit.iter().position(|&id| id == elem_id) {
            return Some(format!("elements[{index}]"));
        }
    }
    mb.elems
        .iter()
        .position(|e| e.id == elem_id)
        .map(|index| format!("elements[{index}]"))
}

// ---------------------------------------------------------------------------
// Registration metadata: struct/property/function surface of the three
// structs, in registration order. Ranges/defaults/updates are the exact
// builder arguments; `sdna` names the DNA field (with bit for flags).
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PropDef {
    pub identifier: &'static str,
    pub kind: &'static str,
    pub subtype: &'static str,
    pub array_len: usize,
    pub sdna: &'static str,
    pub sdna_bit: i32,
    pub sdna_negative: bool,
    pub label: &'static str,
    pub description: &'static str,
    pub range: [f32; 2],
    pub soft_range: [f32; 2],
    pub step: f32,
    pub default_f32: f32,
    pub proportional: bool,
    pub editable: bool,
    pub struct_type: &'static str,
    pub enum_items: &'static str,
    pub getter: &'static str,
    pub setter: &'static str,
    pub editable_func: &'static str,
    pub update: &'static str,
}

const fn prop(identifier: &'static str, kind: &'static str) -> PropDef {
    PropDef {
        identifier,
        kind,
        subtype: "",
        array_len: 0,
        sdna: "",
        sdna_bit: 0,
        sdna_negative: false,
        label: "",
        description: "",
        range: [f32::NEG_INFINITY, f32::INFINITY],
        soft_range: [f32::NAN, f32::NAN],
        step: 0.0,
        default_f32: 0.0,
        proportional: false,
        editable: true,
        struct_type: "",
        enum_items: "",
        getter: "",
        setter: "",
        editable_func: "",
        update: "",
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FunctionDef {
    pub identifier: &'static str,
    pub callback: &'static str,
    pub description: &'static str,
    pub use_reports: bool,
    pub args: &'static [PropDef],
    pub return_prop: Option<PropDef>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StructDef {
    pub identifier: &'static str,
    pub base: &'static str,
    pub sdna: &'static str,
    pub label: &'static str,
    pub description: &'static str,
    pub icon: &'static str,
    pub path_func: &'static str,
    pub props: &'static [PropDef],
    pub functions: &'static [FunctionDef],
}

const UPDATE_DATA: &str = "rna_MetaBall_update_data";
const REDRAW_DATA: &str = "rna_MetaBall_redraw_data";
const SIZE_DESC: &str = "Size of element, use of components depends on element type";

pub const META_ELEMENT_PROPS: &[PropDef] = &[
    PropDef { label: "Type", description: "Metaball type", enum_items: "rna_enum_metaelem_type_items", update: UPDATE_DATA, ..prop("type", "enum") },
    PropDef { subtype: "PROP_TRANSLATION", array_len: 3, sdna: "x", label: "Location", update: UPDATE_DATA, ..prop("co", "float_array") },
    PropDef { subtype: "PROP_QUATERNION", array_len: 4, sdna: "quat", label: "Rotation", description: "Normalized quaternion rotation", update: "rna_MetaBall_update_rotation", ..prop("rotation", "float_array") },
    PropDef { subtype: "PROP_UNSIGNED|PROP_UNIT_LENGTH", sdna: "rad", label: "Radius", range: [0.0, f32::MAX], update: UPDATE_DATA, ..prop("radius", "float") },
    PropDef { subtype: "PROP_DISTANCE", sdna: "expx", proportional: true, range: [0.0, 20.0], label: "Size X", description: SIZE_DESC, update: UPDATE_DATA, ..prop("size_x", "float") },
    PropDef { subtype: "PROP_DISTANCE", sdna: "expy", proportional: true, range: [0.0, 20.0], label: "Size Y", description: SIZE_DESC, update: UPDATE_DATA, ..prop("size_y", "float") },
    PropDef { subtype: "PROP_DISTANCE", sdna: "expz", proportional: true, range: [0.0, 20.0], label: "Size Z", description: SIZE_DESC, update: UPDATE_DATA, ..prop("size_z", "float") },
    // stiffness also carries the metaball translation context upstream.
    PropDef { sdna: "s", range: [0.0, 10.0], label: "Stiffness", description: "Stiffness defines how much of the element to fill", update: UPDATE_DATA, ..prop("stiffness", "float") },
    PropDef { sdna: "flag", sdna_bit: MB_NEGATIVE as i32, label: "Negative", description: "Set metaball as negative one", update: UPDATE_DATA, ..prop("use_negative", "bool") },
    PropDef { sdna: "flag", sdna_bit: MB_SCALE_RAD as i32, sdna_negative: true, label: "Scale Stiffness", description: "Scale stiffness instead of radius", update: REDRAW_DATA, ..prop("use_scale_stiffness", "bool") },
    PropDef { sdna: "flag", sdna_bit: 1, label: "Select", description: "Select element", update: REDRAW_DATA, ..prop("select", "bool") },
    PropDef { sdna: "flag", sdna_bit: MB_HIDE as i32, label: "Hide", description: "Hide element", update: UPDATE_DATA, ..prop("hide", "bool") },
];

const ELEMENTS_NEW_ARGS: &[PropDef] = &[
    PropDef { description: "Type for the new metaball element", enum_items: "rna_enum_metaelem_type_items", default_f32: MB_BALL as f32, ..prop("type", "enum") },
];
const ELEMENTS_REMOVE_ARGS: &[PropDef] = &[
    PropDef { struct_type: "MetaElement", description: "The element to remove", ..prop("element", "pointer") },
];

pub const META_BALL_ELEMENTS_PROPS: &[PropDef] = &[
    PropDef { sdna: "lastelem", struct_type: "MetaElement", label: "Active Element", description: "Last selected element", ..prop("active", "pointer") },
];

pub const META_BALL_ELEMENTS_FUNCTIONS: &[FunctionDef] = &[
    FunctionDef {
        identifier: "new",
        callback: "rna_MetaBall_elements_new",
        description: "Add a new element to the metaball",
        use_reports: false,
        args: ELEMENTS_NEW_ARGS,
        return_prop: Some(PropDef { struct_type: "MetaElement", description: "The newly created metaball element", ..prop("element", "pointer") }),
    },
    FunctionDef {
        identifier: "remove",
        callback: "rna_MetaBall_elements_remove",
        description: "Remove an element from the metaball",
        use_reports: true,
        args: ELEMENTS_REMOVE_ARGS,
        return_prop: None,
    },
    FunctionDef {
        identifier: "clear",
        callback: "rna_MetaBall_elements_clear",
        description: "Remove all elements from the metaball",
        use_reports: false,
        args: &[],
        return_prop: None,
    },
];

pub const META_BALL_PROPS: &[PropDef] = &[
    PropDef { sdna: "elems", struct_type: "MetaElement", label: "Elements", description: "Metaball elements", ..prop("elements", "collection") },
    PropDef { sdna: "flag", enum_items: "prop_update_items", label: "Update", description: "Metaball edit update behavior", update: UPDATE_DATA, ..prop("update_method", "enum") },
    PropDef { subtype: "PROP_DISTANCE", sdna: "wiresize", range: [0.005, 10000.0], soft_range: [0.05, 1000.0], step: 2.5, label: "Viewport Size", description: "Polygonization resolution in the 3D viewport", update: UPDATE_DATA, ..prop("resolution", "float") },
    PropDef { subtype: "PROP_DISTANCE", sdna: "rendersize", range: [0.005, 10000.0], soft_range: [0.025, 1000.0], step: 2.5, label: "Render Size", description: "Polygonization resolution in rendering", update: UPDATE_DATA, ..prop("render_resolution", "float") },
    PropDef { sdna: "thresh", range: [0.0, 5.0], label: "Threshold", description: "Influence of metaball elements", update: UPDATE_DATA, ..prop("threshold", "float") },
    PropDef { sdna: "texspace_flag", sdna_bit: MB_TEXSPACE_FLAG_AUTO as i32, label: "Auto Texture Space", description: "Adjust active object's texture space automatically when transforming object", ..prop("use_auto_texspace", "bool") },
    PropDef { subtype: "PROP_TRANSLATION", array_len: 3, label: "Texture Space Location", description: "Texture space location", editable_func: "rna_Meta_texspace_editable", getter: "rna_Meta_texspace_location_get", setter: "rna_Meta_texspace_location_set", update: UPDATE_DATA, ..prop("texspace_location", "float_array") },
    PropDef { subtype: "PROP_XYZ", array_len: 3, proportional: true, label: "Texture Space Size", description: "Texture space size", editable_func: "rna_Meta_texspace_editable", getter: "rna_Meta_texspace_size_get", setter: "rna_Meta_texspace_size_set", update: UPDATE_DATA, ..prop("texspace_size", "float_array") },
    // Materials use the shared IDMaterials collection (rna_ID.cc) with
    // the rna_IDMaterials_assign_int assignment callback.
    PropDef { sdna: "mat/totcol", struct_type: "Material", label: "Materials", ..prop("materials", "collection") },
    PropDef { getter: "rna_Meta_is_editmode_get", editable: false, label: "Is Editmode", description: "True when used in editmode", ..prop("is_editmode", "bool") },
];

/// Structs registered by `RNA_def_meta`, in order. `MetaBall` also
/// gains animdata properties and the `transform`/`update_gpu_tag`
/// functions from other files (see STATUS).
pub const RNA_DEF_META_STRUCTS: &[StructDef] = &[
    StructDef {
        identifier: "MetaElement",
        base: "",
        sdna: "MetaElem",
        label: "Metaball Element",
        description: "Blobby element in a metaball data-block",
        icon: "ICON_OUTLINER_DATA_META",
        path_func: "rna_MetaElement_path",
        props: META_ELEMENT_PROPS,
        functions: &[],
    },
    StructDef {
        identifier: "MetaBallElements",
        base: "",
        sdna: "MetaBall",
        label: "Metaball Elements",
        description: "Collection of metaball elements",
        icon: "",
        path_func: "",
        props: META_BALL_ELEMENTS_PROPS,
        functions: META_BALL_ELEMENTS_FUNCTIONS,
    },
    StructDef {
        identifier: "MetaBall",
        base: "ID",
        sdna: "",
        label: "MetaBall",
        description: "Metaball data-block to define blobby surfaces",
        icon: "ICON_META_DATA",
        path_func: "",
        props: META_BALL_PROPS,
        functions: &[],
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enum_tables_have_exact_values() {
        assert_eq!(enum_value(META_ELEM_TYPE_ITEMS, "ELLIPSOID"), Some(6));
        assert_eq!(enum_value(META_ELEM_TYPE_ITEMS, "CAPSULE"), Some(4));
        assert_eq!(enum_identifier(UPDATE_METHOD_ITEMS, 2), Some("FAST"));
        assert_eq!(enum_identifier(UPDATE_METHOD_ITEMS, 3), Some("NEVER"));
    }

    #[test]
    fn new_element_defaults_per_type() {
        let mut mb = MetaBall::new("Meta", 1);
        let ball = rna_metaball_elements_new(&mut mb, MB_BALL);
        let e = mb.elem(ball).unwrap();
        assert_eq!(e.exp, [1.0; 3]);
        assert_eq!(e.rad, 2.0);
        assert!(e.flag_get(MB_SCALE_RAD));
        assert!(!e.use_scale_stiffness());
        let ell = rna_metaball_elements_new(&mut mb, MB_ELLIPSOID);
        assert_eq!(mb.elem(ell).unwrap().exp, [1.2, 0.8, 1.0]);
        // Unknown type: ball type, zero dimensions.
        let odd = rna_metaball_elements_new(&mut mb, 99);
        assert_eq!(mb.elem(odd).unwrap().elem_type, MB_BALL);
        assert_eq!(mb.elem(odd).unwrap().exp, [0.0; 3]);
        assert_eq!(mb.deg_tags.len(), 3);
        assert_eq!(mb.notifiers, vec![NC_GEOM | ND_DATA; 3]);
    }

    #[test]
    fn no_users_skips_tagging() {
        let mut mb = MetaBall::new("Meta", 0);
        let id = rna_metaball_elements_new(&mut mb, MB_BALL);
        rna_metaball_update_data(&mut mb, &mut [], 0);
        rna_metaball_elements_remove(&mut mb, id).unwrap();
        rna_metaball_elements_clear(&mut mb);
        assert!(mb.deg_tags.is_empty());
        assert!(mb.notifiers.is_empty());
        // Redraw does not check users.
        rna_metaball_redraw_data(&mut mb);
        assert_eq!(mb.deg_tags, vec![ID_RECALC_SYNC_TO_EVAL]);
    }

    #[test]
    fn remove_missing_element_reports_error() {
        let mut mb = MetaBall::new("Meta.001", 1);
        let err = rna_metaball_elements_remove(&mut mb, 42).unwrap_err();
        assert_eq!(err, "Metaball 'Meta.001' does not contain spline given");
    }

    #[test]
    fn texspace_editable_and_accessors() {
        let mut mb = MetaBall::default();
        assert_eq!(rna_meta_texspace_editable(&mb), 0);
        mb.texspace_flag = 0;
        assert_eq!(rna_meta_texspace_editable(&mb), PROP_EDITABLE);
        rna_meta_texspace_location_set(&mut mb, [1.0, 2.0, 3.0]);
        rna_meta_texspace_size_set(&mut mb, [4.0, 5.0, 6.0]);
        assert_eq!(rna_meta_texspace_location_get(&mb), [1.0, 2.0, 3.0]);
        assert_eq!(rna_meta_texspace_size_get(&mb), [4.0, 5.0, 6.0]);
    }

    #[test]
    fn rotation_update_normalises_quaternion() {
        let mut mb = MetaBall::new("Meta", 1);
        let id = rna_metaball_elements_new(&mut mb, MB_BALL);
        mb.elem_mut(id).unwrap().quat = [2.0, 0.0, 0.0, 0.0];
        rna_metaball_update_rotation(&mut mb, id, &mut [], 0);
        assert_eq!(mb.elem(id).unwrap().quat, [1.0, 0.0, 0.0, 0.0]);
    }

    #[test]
    fn family_property_copy_by_basis_name() {
        let mut family = vec![
            MetaBall::new("Meta", 1),
            MetaBall::new("Meta.001", 1),
            MetaBall::new("Other", 1),
        ];
        family[0].wiresize = 0.1;
        family[0].thresh = 1.5;
        family[0].flag = MB_UPDATE_NEVER;
        assert_eq!(mball_properties_copy(&mut family, 0), 1);
        assert_eq!(family[1].wiresize, 0.1);
        assert_eq!(family[1].thresh, 1.5);
        assert_eq!(family[1].flag, MB_UPDATE_NEVER);
        assert_eq!(family[1].deg_tags, vec![0]);
        assert_eq!(family[2].wiresize, 0.4);
        assert_eq!(split_name_number("Meta.012"), ("Meta", 12));
        assert_eq!(split_name_number("Meta"), ("Meta", 0));
    }

    #[test]
    fn editmode_and_element_path() {
        let mut mb = MetaBall::new("Meta", 1);
        let a = rna_metaball_elements_new(&mut mb, MB_BALL);
        let b = rna_metaball_elements_new(&mut mb, MB_CUBE);
        assert!(!rna_meta_is_editmode_get(&mb));
        assert_eq!(rna_metaelement_path(&mb, b).as_deref(), Some("elements[1]"));
        mb.editelems = Some(vec![b, a]);
        assert!(rna_meta_is_editmode_get(&mb));
        assert_eq!(rna_metaelement_path(&mb, b).as_deref(), Some("elements[0]"));
        assert_eq!(rna_metaelement_path(&mb, 999), None);
    }

    #[test]
    fn metadata_surface() {
        assert_eq!(RNA_DEF_META_STRUCTS.len(), 3);
        assert_eq!(META_ELEMENT_PROPS.len(), 12);
        assert_eq!(META_BALL_PROPS.len(), 10);
        let size_x = META_ELEMENT_PROPS.iter().find(|p| p.identifier == "size_x").unwrap();
        assert_eq!(size_x.range, [0.0, 20.0]);
        assert!(size_x.proportional);
        let res = META_BALL_PROPS.iter().find(|p| p.identifier == "resolution").unwrap();
        assert_eq!(res.soft_range, [0.05, 1000.0]);
        assert_eq!(res.step, 2.5);
    }
}

// Modifier stack core: type registry metadata, stack queries (find,
// cage index, enabled, data masks), virtual modifiers, persistent UIDs,
// error strings and deform dispatch. Per-type evaluation callbacks live
// in the modifiers module; here they are trait objects supplied by the
// caller, keyed by the same type ids as DNA.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/modifier.cc";
pub const ORIGINAL_LINES: usize = 1597;
pub const STATUS: &str = "written-partial: per-type modifier callbacks/registry population (MOD module), blend file IO incl. fluid/smoke replacement, depsgraph evaluated-object lookup and GeometrySet deform emulation are caller stages; stack logic, cage/mask/UID/name/path kernels are implemented";

use std::collections::HashSet;

// ModifierMode (DNA_modifier_types.h).
pub const MODE_REALTIME: u32 = 1 << 0;
pub const MODE_RENDER: u32 = 1 << 1;
pub const MODE_EDITMODE: u32 = 1 << 2;
pub const MODE_ON_CAGE: u32 = 1 << 3;
pub const MODE_VIRTUAL: u32 = 1 << 5;
pub const MODE_APPLY_ON_SPLINE: u32 = 1 << 6;
pub const MODE_DISABLE_TEMPORARY: u32 = 1u32 << 31;
// ModifierFlag.
pub const FLAG_OVERRIDE_LIBRARY_LOCAL: i16 = 1 << 0;
pub const FLAG_SHARED_CACHES: i16 = 1 << 1;
pub const FLAG_ACTIVE: i16 = 1 << 2;
pub const FLAG_USER_MODIFIED: i16 = 1 << 3;
pub const FLAG_PIN_LAST: i16 = 1 << 4;
// ModifierTypeFlag (BKE_modifier.hh).
pub const TYPE_ACCEPTS_MESH: u32 = 1 << 0;
pub const TYPE_ACCEPTS_CVS: u32 = 1 << 1;
pub const TYPE_SUPPORTS_MAPPING: u32 = 1 << 2;
pub const TYPE_SUPPORTS_EDITMODE: u32 = 1 << 3;
pub const TYPE_ENABLE_IN_EDITMODE: u32 = 1 << 4;
pub const TYPE_REQUIRES_ORIGINAL_DATA: u32 = 1 << 5;
pub const TYPE_USES_POINT_CACHE: u32 = 1 << 6;
pub const TYPE_SINGLE: u32 = 1 << 7;
pub const TYPE_NO_USER_ADD: u32 = 1 << 8;
pub const TYPE_ACCEPTS_VERTEX_COS_ONLY: u32 = 1 << 10;
pub const TYPE_ACCEPTS_BMESH: u32 = 1 << 11;
pub const TYPE_ACCEPTS_GREASE_PENCIL: u32 = 1 << 12;
// ModifierApplyFlag.
pub const APPLY_RENDER: u32 = 1 << 0;
pub const APPLY_USECACHE: u32 = 1 << 1;
pub const APPLY_ORCO: u32 = 1 << 2;
pub const APPLY_IGNORE_SIMPLIFY: u32 = 1 << 3;
pub const APPLY_TO_ORIGINAL: u32 = 1 << 4;

pub const UI_PANEL_DATA_EXPAND_ROOT: i16 = 1;
pub const PANEL_PREFIX: &str = "MOD_PT_";
pub const MAX_NAME: usize = 64;

/// Modifier type ids in DNA order (values are written to files).
pub mod modifier_type {
    pub const NONE: i32 = 0;
    pub const SUBSURF: i32 = 1;
    pub const LATTICE: i32 = 2;
    pub const CURVE: i32 = 3;
    pub const BUILD: i32 = 4;
    pub const MIRROR: i32 = 5;
    pub const DECIMATE: i32 = 6;
    pub const WAVE: i32 = 7;
    pub const ARMATURE: i32 = 8;
    pub const HOOK: i32 = 9;
    pub const SOFTBODY: i32 = 10;
    pub const BOOLEAN: i32 = 11;
    pub const ARRAY: i32 = 12;
    pub const EDGE_SPLIT: i32 = 13;
    pub const DISPLACE: i32 = 14;
    pub const UV_PROJECT: i32 = 15;
    pub const SMOOTH: i32 = 16;
    pub const CAST: i32 = 17;
    pub const MESH_DEFORM: i32 = 18;
    pub const PARTICLE_SYSTEM: i32 = 19;
    pub const PARTICLE_INSTANCE: i32 = 20;
    pub const EXPLODE: i32 = 21;
    pub const CLOTH: i32 = 22;
    pub const COLLISION: i32 = 23;
    pub const BEVEL: i32 = 24;
    pub const SHRINKWRAP: i32 = 25;
    pub const FLUIDSIM_DEPRECATED: i32 = 26;
    pub const MASK: i32 = 27;
    pub const SIMPLE_DEFORM: i32 = 28;
    pub const MULTIRES: i32 = 29;
    pub const SURFACE: i32 = 30;
    pub const SMOKE_DEPRECATED: i32 = 31;
    pub const SHAPE_KEY: i32 = 32;
    pub const SOLIDIFY: i32 = 33;
    pub const SCREW: i32 = 34;
    pub const WARP: i32 = 35;
    pub const WEIGHT_VG_EDIT: i32 = 36;
    pub const WEIGHT_VG_MIX: i32 = 37;
    pub const WEIGHT_VG_PROXIMITY: i32 = 38;
    pub const OCEAN: i32 = 39;
    pub const DYNAMIC_PAINT: i32 = 40;
    pub const REMESH: i32 = 41;
    pub const SKIN: i32 = 42;
    pub const LAPLACIAN_SMOOTH: i32 = 43;
    pub const TRIANGULATE: i32 = 44;
    pub const UV_WARP: i32 = 45;
    pub const MESH_CACHE: i32 = 46;
    pub const LAPLACIAN_DEFORM: i32 = 47;
    pub const WIREFRAME: i32 = 48;
    pub const DATA_TRANSFER: i32 = 49;
    pub const NORMAL_EDIT: i32 = 50;
    pub const CORRECTIVE_SMOOTH: i32 = 51;
    pub const MESH_SEQUENCE_CACHE: i32 = 52;
    pub const SURFACE_DEFORM: i32 = 53;
    pub const WEIGHTED_NORMAL: i32 = 54;
    pub const WELD: i32 = 55;
    pub const FLUID: i32 = 56;
    pub const NODES: i32 = 57;
    pub const MESH_TO_VOLUME: i32 = 58;
    pub const VOLUME_DISPLACE: i32 = 59;
    pub const VOLUME_TO_MESH: i32 = 60;
    pub const GP_OPACITY: i32 = 61;
    pub const GP_SUBDIV: i32 = 62;
    pub const GP_COLOR: i32 = 63;
    pub const GP_TINT: i32 = 64;
    pub const GP_SMOOTH: i32 = 65;
    pub const GP_OFFSET: i32 = 66;
    pub const GP_NOISE: i32 = 67;
    pub const GP_MIRROR: i32 = 68;
    pub const GP_THICKNESS: i32 = 69;
    pub const GP_LATTICE: i32 = 70;
    pub const GP_DASH: i32 = 71;
    pub const GP_MULTIPLY: i32 = 72;
    pub const GP_LENGTH: i32 = 73;
    pub const GP_WEIGHT_ANGLE: i32 = 74;
    pub const GP_ARRAY: i32 = 75;
    pub const GP_WEIGHT_PROXIMITY: i32 = 76;
    pub const GP_HOOK: i32 = 77;
    pub const GP_LINEART: i32 = 78;
    pub const GP_ARMATURE: i32 = 79;
    pub const GP_TIME: i32 = 80;
    pub const GP_ENVELOPE: i32 = 81;
    pub const GP_OUTLINE: i32 = 82;
    pub const GP_SHRINKWRAP: i32 = 83;
    pub const GP_BUILD: i32 = 84;
    pub const GP_SIMPLIFY: i32 = 85;
    pub const GP_TEXTURE: i32 = 86;
    pub const NUM_TYPES: i32 = 87;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModifierTypeType {
    None,
    OnlyDeform,
    Constructive,
    Nonconstructive,
    DeformOrConstruct,
    NonGeometrical,
}

/// Registry metadata for one modifier type. Callback presence is modelled
/// as booleans; the callbacks themselves are caller trait objects.
#[derive(Clone, Debug)]
pub struct ModifierTypeInfo {
    pub name: &'static str,
    pub idname: &'static str,
    pub struct_name: &'static str,
    pub type_: ModifierTypeType,
    pub flags: u32,
    pub has_deform_verts: bool,
    pub has_deform_matrices_em: bool,
    pub has_modify_geometry_set: bool,
    pub depends_on_time: bool,
    pub depends_on_normals: bool,
}

const fn info(
    name: &'static str,
    idname: &'static str,
    type_: ModifierTypeType,
    flags: u32,
) -> ModifierTypeInfo {
    ModifierTypeInfo {
        name,
        idname,
        struct_name: "",
        type_,
        flags,
        has_deform_verts: matches!(type_, ModifierTypeType::OnlyDeform),
        has_deform_matrices_em: false,
        has_modify_geometry_set: false,
        depends_on_time: false,
        depends_on_normals: false,
    }
}

/// Built-in classification for the common mesh modifiers. Types not
/// listed return `None` here and must be registered by their module,
/// mirroring how the upstream registry is populated externally.
pub fn builtin_type_info(type_id: i32) -> Option<ModifierTypeInfo> {
    use modifier_type as t;
    use ModifierTypeType::*;
    let deform = TYPE_ACCEPTS_MESH | TYPE_SUPPORTS_EDITMODE | TYPE_ENABLE_IN_EDITMODE;
    Some(match type_id {
        t::SUBSURF => info("Subdivision Surface", "subsurf", Constructive, TYPE_ACCEPTS_MESH | TYPE_SUPPORTS_EDITMODE | TYPE_ENABLE_IN_EDITMODE | TYPE_SUPPORTS_MAPPING),
        t::LATTICE => info("Lattice", "lattice", OnlyDeform, deform),
        t::CURVE => info("Curve", "curve", OnlyDeform, deform),
        t::BUILD => info("Build", "build", Nonconstructive, TYPE_ACCEPTS_MESH),
        t::MIRROR => info("Mirror", "mirror", Constructive, TYPE_ACCEPTS_MESH | TYPE_SUPPORTS_EDITMODE | TYPE_ENABLE_IN_EDITMODE),
        t::DECIMATE => info("Decimate", "decimate", Nonconstructive, TYPE_ACCEPTS_MESH),
        t::WAVE => info("Wave", "wave", OnlyDeform, deform),
        t::ARMATURE => {
            let mut i = info("Armature", "armature", OnlyDeform, deform);
            i.has_deform_matrices_em = true;
            i
        }
        t::HOOK => info("Hook", "hook", OnlyDeform, deform | TYPE_REQUIRES_ORIGINAL_DATA),
        t::BOOLEAN => info("Boolean", "boolean", Nonconstructive, TYPE_ACCEPTS_MESH),
        t::ARRAY => info("Array", "array", Constructive, TYPE_ACCEPTS_MESH | TYPE_SUPPORTS_EDITMODE | TYPE_ENABLE_IN_EDITMODE),
        t::EDGE_SPLIT => info("Edge Split", "edgesplit", Nonconstructive, TYPE_ACCEPTS_MESH),
        t::DISPLACE => info("Displace", "displace", OnlyDeform, deform),
        t::UV_PROJECT => info("UV Project", "uvproject", NonGeometrical, TYPE_ACCEPTS_MESH),
        t::SMOOTH => info("Smooth", "smooth", OnlyDeform, deform),
        t::CAST => info("Cast", "cast", OnlyDeform, deform),
        t::MESH_DEFORM => info("Mesh Deform", "meshdeform", OnlyDeform, deform),
        t::MASK => info("Mask", "mask", Nonconstructive, TYPE_ACCEPTS_MESH),
        t::SIMPLE_DEFORM => info("Simple Deform", "simpledeform", OnlyDeform, deform),
        t::MULTIRES => info("Multiresolution", "multires", Constructive, TYPE_ACCEPTS_MESH | TYPE_SUPPORTS_EDITMODE | TYPE_ENABLE_IN_EDITMODE | TYPE_SUPPORTS_MAPPING),
        t::SHAPE_KEY => info("Shape Key", "shapekey", OnlyDeform, deform),
        t::SOLIDIFY => info("Solidify", "solidify", Constructive, TYPE_ACCEPTS_MESH | TYPE_SUPPORTS_EDITMODE | TYPE_ENABLE_IN_EDITMODE),
        t::SCREW => info("Screw", "screw", Constructive, TYPE_ACCEPTS_MESH),
        t::WARP => info("Warp", "warp", OnlyDeform, deform),
        t::WEIGHT_VG_EDIT => info("Vertex Weight Edit", "weightvgedit", NonGeometrical, TYPE_ACCEPTS_MESH),
        t::WEIGHT_VG_MIX => info("Vertex Weight Mix", "weightvgmix", NonGeometrical, TYPE_ACCEPTS_MESH),
        t::WEIGHT_VG_PROXIMITY => info("Vertex Weight Proximity", "weightvgproximity", NonGeometrical, TYPE_ACCEPTS_MESH),
        t::REMESH => info("Remesh", "remesh", Nonconstructive, TYPE_ACCEPTS_MESH),
        t::SKIN => info("Skin", "skin", Constructive, TYPE_ACCEPTS_MESH),
        t::TRIANGULATE => info("Triangulate", "triangulate", Nonconstructive, TYPE_ACCEPTS_MESH),
        t::UV_WARP => info("UV Warp", "uvwarp", NonGeometrical, TYPE_ACCEPTS_MESH),
        t::MESH_CACHE => info("Mesh Cache", "meshcache", OnlyDeform, TYPE_ACCEPTS_MESH),
        t::WIREFRAME => info("Wireframe", "wireframe", Constructive, TYPE_ACCEPTS_MESH),
        t::DATA_TRANSFER => info("Data Transfer", "datatransfer", NonGeometrical, TYPE_ACCEPTS_MESH),
        t::NORMAL_EDIT => info("Normal Edit", "normaledit", NonGeometrical, TYPE_ACCEPTS_MESH),
        t::CORRECTIVE_SMOOTH => info("Corrective Smooth", "correctivesmooth", OnlyDeform, deform),
        t::SURFACE_DEFORM => info("Surface Deform", "surfacedeform", OnlyDeform, deform),
        t::WEIGHTED_NORMAL => info("Weighted Normal", "weightednormal", NonGeometrical, TYPE_ACCEPTS_MESH),
        t::WELD => info("Weld", "weld", Nonconstructive, TYPE_ACCEPTS_MESH),
        t::NODES => {
            let mut i = info("Geometry Nodes", "nodes", Nonconstructive, TYPE_ACCEPTS_MESH | TYPE_SUPPORTS_EDITMODE | TYPE_ENABLE_IN_EDITMODE);
            i.has_modify_geometry_set = true;
            i
        }
        _ => return Option::None,
    })
}

pub fn type_panel_id(info: &ModifierTypeInfo) -> String {
    format!("{PANEL_PREFIX}{}", info.idname)
}

/// One modifier in a stack. `object_ref` is the referenced object id for
/// deform-style modifiers (armature/lattice/curve/mesh-deform target),
/// `totlvl` is read for multires.
#[derive(Clone, Debug, PartialEq)]
pub struct ModifierData {
    pub type_id: i32,
    pub mode: u32,
    pub execution_time: f32,
    pub flag: i16,
    pub ui_expand_flag: i16,
    pub layout_panel_open_flag: u16,
    pub persistent_uid: i32,
    pub name: String,
    pub error: Option<String>,
    pub object_ref: Option<i32>,
    pub object_ref_selected: bool,
    pub object_ref_data_id: Option<i32>,
    pub totlvl: i8,
    /// Caller-defined disabled state (the type's is_disabled callback).
    pub disabled: bool,
    pub id_links: Vec<i32>,
}

impl ModifierData {
    /// Allocate-and-init: name from type, realtime+render on, editmode
    /// on when the type enables it, root panel expanded.
    pub fn new(type_id: i32, info: &ModifierTypeInfo) -> Self {
        let mut mode = MODE_REALTIME | MODE_RENDER;
        if info.flags & TYPE_ENABLE_IN_EDITMODE != 0 {
            mode |= MODE_EDITMODE;
        }
        Self {
            type_id,
            mode,
            execution_time: 0.0,
            flag: FLAG_OVERRIDE_LIBRARY_LOCAL,
            ui_expand_flag: UI_PANEL_DATA_EXPAND_ROOT,
            layout_panel_open_flag: 0,
            persistent_uid: 0,
            name: info.name.to_string(),
            error: None,
            object_ref: None,
            object_ref_selected: false,
            object_ref_data_id: None,
            totlvl: 0,
            disabled: false,
            id_links: Vec::new(),
        }
    }
    pub fn panel_expand(&mut self) {
        self.ui_expand_flag |= UI_PANEL_DATA_EXPAND_ROOT;
    }
    /// Error and warning share one field; message truncated to the
    /// upstream 512-byte buffer (511 chars + NUL).
    pub fn set_error(&mut self, message: &str) {
        self.error = Some(message.chars().take(511).collect());
    }
    pub fn set_warning(&mut self, message: &str) {
        self.set_error(message);
    }
    pub fn supports_mapping(&self, info: &ModifierTypeInfo) -> bool {
        info.type_ == ModifierTypeType::OnlyDeform || info.flags & TYPE_SUPPORTS_MAPPING != 0
    }
    pub fn is_same_topology(&self, info: &ModifierTypeInfo) -> bool {
        matches!(
            info.type_,
            ModifierTypeType::OnlyDeform | ModifierTypeType::NonGeometrical
        )
    }
    pub fn is_non_geometrical(&self, info: &ModifierTypeInfo) -> bool {
        info.type_ == ModifierTypeType::NonGeometrical
    }
    pub fn supports_cage(&self, info: &ModifierTypeInfo) -> bool {
        !self.disabled
            && info.flags & TYPE_SUPPORTS_EDITMODE != 0
            && self.supports_mapping(info)
    }
    pub fn could_be_cage(&self, info: &ModifierTypeInfo) -> bool {
        self.mode & MODE_REALTIME != 0
            && self.mode & MODE_EDITMODE != 0
            && !self.disabled
            && self.supports_mapping(info)
    }
    pub fn is_enabled(&self, info: &ModifierTypeInfo, required_mode: u32) -> bool {
        if self.mode & required_mode != required_mode {
            return false;
        }
        if self.disabled {
            return false;
        }
        if self.mode & MODE_DISABLE_TEMPORARY != 0 {
            return false;
        }
        if required_mode & MODE_EDITMODE != 0 && info.flags & TYPE_SUPPORTS_EDITMODE == 0 {
            return false;
        }
        true
    }
    pub fn is_correctable_deformed(&self, info: &ModifierTypeInfo) -> bool {
        info.has_deform_matrices_em
    }
}

/// Make `name` unique within the stack with `.001`-style suffixes,
/// truncated to the 64-byte DNA name field.
pub fn unique_name(stack: &[ModifierData], index: usize, base_name: &str) -> String {
    let taken: HashSet<&str> = stack
        .iter()
        .enumerate()
        .filter(|(i, _)| *i != index)
        .map(|(_, m)| m.name.as_str())
        .collect();
    let truncate = |s: &str| -> String { s.chars().take(MAX_NAME - 1).collect() };
    let base = truncate(base_name);
    if !taken.contains(base.as_str()) {
        return base;
    }
    for n in 1..1000 {
        let suffix = format!(".{n:03}");
        let keep = (MAX_NAME - 1).saturating_sub(suffix.len());
        let candidate = format!("{}{}", base.chars().take(keep).collect::<String>(), suffix);
        if !taken.contains(candidate.as_str()) {
            return candidate;
        }
    }
    base
}

pub fn find_by_type(stack: &[ModifierData], type_id: i32) -> Option<usize> {
    stack.iter().position(|m| m.type_id == type_id)
}
pub fn find_by_name(stack: &[ModifierData], name: &str) -> Option<usize> {
    stack.iter().position(|m| m.name == name)
}
pub fn find_by_persistent_uid(stack: &[ModifierData], uid: i32) -> Option<usize> {
    stack.iter().position(|m| m.persistent_uid == uid)
}
pub fn clear_errors(stack: &mut [ModifierData]) {
    for m in stack {
        m.error = None;
    }
}

/// Remove from stack; active flag moves to next, else previous.
pub fn remove_from_list(stack: &mut Vec<ModifierData>, index: usize) -> Option<ModifierData> {
    if index >= stack.len() {
        return None;
    }
    let was_active = stack[index].flag & FLAG_ACTIVE != 0;
    let removed = stack.remove(index);
    if was_active && !stack.is_empty() {
        let new_active = index.min(stack.len() - 1);
        for (i, m) in stack.iter_mut().enumerate() {
            if i == new_active {
                m.flag |= FLAG_ACTIVE;
            } else {
                m.flag &= !FLAG_ACTIVE;
            }
        }
    }
    Some(removed)
}

/// Cage index scan: last modifier that is realtime+editmode+on-cage with
/// mapping support, stopping at the first enabled editmode modifier
/// without mapping. Also reports last possible cage index.
pub fn get_cage_index(
    stack: &[ModifierData],
    infos: &[Option<ModifierTypeInfo>],
) -> (i32, i32) {
    let mut cage_index = -1i32;
    let mut last_possible = -1i32;
    for (i, md) in stack.iter().enumerate() {
        let Some(info) = infos.get(i).and_then(|o| o.as_ref()) else {
            continue;
        };
        if md.disabled {
            continue;
        }
        if info.flags & TYPE_SUPPORTS_EDITMODE == 0 {
            continue;
        }
        if md.mode & MODE_DISABLE_TEMPORARY != 0 {
            continue;
        }
        let supports_mapping = md.supports_mapping(info);
        if supports_mapping {
            last_possible = i as i32;
        }
        if md.mode & MODE_REALTIME == 0 || md.mode & MODE_EDITMODE == 0 {
            continue;
        }
        if !supports_mapping {
            break;
        }
        if md.mode & MODE_ON_CAGE != 0 {
            cage_index = i as i32;
        }
    }
    (cage_index, last_possible)
}

/// Custom-data mask requirements, accumulated from the end of the stack
/// so each modifier's mask includes everything later modifiers need.
/// ORCO is dropped unless some enabled deform modifier exists.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DataMask {
    pub vmask: u32,
    pub emask: u32,
    pub lmask: u32,
    pub pmask: u32,
}
pub const CD_MASK_ORCO: u32 = 1 << 0;
impl DataMask {
    pub fn update(&mut self, other: &DataMask) {
        self.vmask |= other.vmask;
        self.emask |= other.emask;
        self.lmask |= other.lmask;
        self.pmask |= other.pmask;
    }
}
pub fn calc_data_masks(
    stack: &[ModifierData],
    infos: &[Option<ModifierTypeInfo>],
    required_masks: &[DataMask],
    required_mode: u32,
    final_mask: &mut DataMask,
) -> Vec<DataMask> {
    let mut masks = vec![DataMask::default(); stack.len()];
    let mut have_deform = false;
    for i in 0..stack.len() {
        if let Some(info) = infos.get(i).and_then(|o| o.as_ref()) {
            if stack[i].is_enabled(info, required_mode) {
                if info.type_ == ModifierTypeType::OnlyDeform {
                    have_deform = true;
                }
                masks[i] = required_masks.get(i).copied().unwrap_or_default();
            }
        }
        if !have_deform {
            masks[i].vmask &= !CD_MASK_ORCO;
        }
    }
    if !have_deform {
        final_mask.vmask &= !CD_MASK_ORCO;
    }
    // Accumulate backwards: mask[i] |= mask[i+1], last |= final.
    let mut accumulated = *final_mask;
    for i in (0..stack.len()).rev() {
        masks[i].update(&accumulated);
        accumulated = masks[i];
    }
    masks
}

/// Virtual modifiers prepended from parenting/shape keys.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VirtualContext {
    pub parent_type: Option<i32>, // object type ids below
    pub parent_is_skeleton: bool,
    pub parent_id: Option<i32>,
    pub track_flag: i32,
    pub object_type: i32,
    pub has_shape_key: bool,
    pub shape_edit_mode: bool,
}
pub const OB_MESH: i32 = 1;
pub const OB_CURVES_LEGACY: i32 = 2;
pub const OB_LATTICE: i32 = 10;
pub const OB_ARMATURE: i32 = 11;
pub const OB_GREASE_PENCIL: i32 = 12;

pub fn virtual_modifier_list(
    stack: &[ModifierData],
    ctx: &VirtualContext,
    infos: &dyn Fn(i32) -> Option<ModifierTypeInfo>,
) -> Vec<ModifierData> {
    let mut out: Vec<ModifierData> = Vec::new();
    let make_virtual = |type_id: i32| -> Option<ModifierData> {
        let info = infos(type_id)?;
        let mut md = ModifierData::new(type_id, &info);
        md.mode |= MODE_VIRTUAL;
        Some(md)
    };
    if ctx.parent_is_skeleton {
        let parent_mod = match ctx.parent_type {
            Some(OB_ARMATURE) => Some(modifier_type::ARMATURE),
            Some(OB_CURVES_LEGACY) => Some(modifier_type::CURVE),
            Some(OB_LATTICE) => Some(modifier_type::LATTICE),
            _ => None,
        };
        if let Some(type_id) = parent_mod {
            if let Some(mut md) = make_virtual(type_id) {
                md.object_ref = ctx.parent_id;
                out.push(md);
            }
        }
    }
    if matches!(ctx.object_type, OB_MESH | OB_LATTICE) && ctx.has_shape_key {
        if let Some(mut md) = make_virtual(modifier_type::SHAPE_KEY) {
            if ctx.object_type == OB_MESH && ctx.shape_edit_mode {
                md.mode |= MODE_EDITMODE | MODE_ON_CAGE;
            } else {
                md.mode &= !MODE_EDITMODE;
            }
            out.insert(0, md);
        }
    }
    out.extend(stack.iter().cloned());
    out
}

/// First selected deform target of `type_id`, else the last one.
pub fn deformed_by(stack: &[ModifierData], type_id: i32) -> Option<i32> {
    let mut last = None;
    for md in stack {
        if md.type_id == type_id {
            last = md.object_ref;
            if md.object_ref.is_some() && md.object_ref_selected {
                return md.object_ref;
            }
        }
    }
    last
}
pub fn uses_multires(stack: &[ModifierData]) -> bool {
    stack
        .iter()
        .any(|m| m.type_id == modifier_type::MULTIRES && m.totlvl != 0)
}
pub fn uses_armature(stack: &[ModifierData], armature_data_id: i32) -> bool {
    stack.iter().any(|m| {
        matches!(
            m.type_id,
            modifier_type::ARMATURE | modifier_type::GP_ARMATURE
        ) && m.object_ref.is_some()
            && m.object_ref_data_id == Some(armature_data_id)
    })
}
pub fn is_correctable_deformed_stack(
    stack: &[ModifierData],
    infos: &[Option<ModifierTypeInfo>],
    in_edit_mode: bool,
) -> bool {
    let required = MODE_REALTIME | if in_edit_mode { MODE_EDITMODE } else { 0 };
    stack.iter().enumerate().any(|(i, md)| {
        infos
            .get(i)
            .and_then(|o| o.as_ref())
            .map(|info| md.is_enabled(info, required) && md.is_correctable_deformed(info))
            .unwrap_or(false)
    })
}

/// Insert at the end, before pin-last modifiers; deform-only-required
/// types (and Hook) go after the leading deform-only run instead.
pub fn add_at_end_if_possible(
    stack: &mut Vec<ModifierData>,
    new_md: ModifierData,
    infos: &dyn Fn(i32) -> Option<ModifierTypeInfo>,
) {
    let mut insert_at = stack.len();
    while insert_at > 0 && stack[insert_at - 1].flag & FLAG_PIN_LAST != 0 {
        insert_at -= 1;
    }
    if let Some(info) = infos(new_md.type_id) {
        let check_deform_only = info.flags & TYPE_REQUIRES_ORIGINAL_DATA != 0
            || new_md.type_id == modifier_type::HOOK;
        if check_deform_only {
            insert_at = 0;
            while insert_at < stack.len() {
                let is_deform = infos(stack[insert_at].type_id)
                    .map(|i| i.type_ == ModifierTypeType::OnlyDeform)
                    .unwrap_or(false);
                if !is_deform {
                    break;
                }
                if insert_at + 1 < stack.len()
                    && stack[insert_at + 1].flag & FLAG_PIN_LAST != 0
                {
                    insert_at += 1;
                    break;
                }
                insert_at += 1;
            }
        }
    }
    stack.insert(insert_at, new_md);
}

/// Persistent UID: hash of name (plus library path when linked) seeds an
/// RNG; draw positive ids until one is unused in the stack.
pub fn persistent_uid_init(
    stack: &[ModifierData],
    name: &str,
    library_path: Option<&str>,
) -> i32 {
    let mut hash: u64 = 0xcbf29ce484222325;
    let mut mix = |bytes: &[u8]| {
        for &b in bytes {
            hash ^= u64::from(b);
            hash = hash.wrapping_mul(0x100000001b3);
        }
    };
    mix(name.as_bytes());
    if let Some(path) = library_path {
        mix(path.as_bytes());
    }
    let mut state = (hash as u32) | 1;
    loop {
        // xorshift32
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        let uid = (state & 0x7fff_ffff) as i32;
        if uid > 0 && find_by_persistent_uid(stack, uid).is_none() {
            return uid;
        }
    }
}
pub fn persistent_uids_are_valid(stack: &[ModifierData]) -> bool {
    let mut seen = HashSet::new();
    for md in stack {
        if md.persistent_uid <= 0 || !seen.insert(md.persistent_uid) {
            return false;
        }
    }
    true
}

/// Relative-path base for modifier file paths.
pub fn path_relbase<'a>(
    blend_filepath: &'a str,
    is_linked: bool,
    id_blend_path: &'a str,
    temp_dir: &'a str,
) -> &'a str {
    if !blend_filepath.is_empty() || is_linked {
        id_blend_path
    } else {
        temp_dir
    }
}
pub fn path_init(blendfile_path: &str, temp_dir: &str, name: &str) -> String {
    if blendfile_path.is_empty() {
        format!("{temp_dir}/{name}")
    } else {
        format!("//{name}")
    }
}

/// Deform dispatch: direct deform callback when present; otherwise the
/// caller may emulate through geometry evaluation, accepted only when
/// topology is unchanged.
pub fn deform_verts(
    info: &ModifierTypeInfo,
    positions: &mut [[f32; 3]],
    deform: Option<&mut dyn FnMut(&mut [[f32; 3]])>,
    emulate: Option<&mut dyn FnMut(&[[f32; 3]]) -> Option<Vec<[f32; 3]>>>,
) -> bool {
    if info.has_deform_verts {
        if let Some(deform) = deform {
            deform(positions);
            return true;
        }
    }
    if info.has_modify_geometry_set {
        if let Some(emulate) = emulate {
            if let Some(deformed) = emulate(positions) {
                if deformed.len() == positions.len() {
                    positions.copy_from_slice(&deformed);
                    return true;
                }
            }
        }
    }
    false
}

/// Scoped execution timer: accumulates elapsed seconds into the modifier
/// on drop (clock supplied for testability).
pub struct ScopedModifierTimer<'a> {
    execution_time: &'a mut f32,
    start: f64,
    now: &'a dyn Fn() -> f64,
}
impl<'a> ScopedModifierTimer<'a> {
    pub fn new(md: &'a mut ModifierData, now: &'a dyn Fn() -> f64) -> Self {
        Self {
            start: now(),
            execution_time: &mut md.execution_time,
            now,
        }
    }
}
impl Drop for ScopedModifierTimer<'_> {
    fn drop(&mut self) {
        *self.execution_time = ((self.now)() - self.start) as f32;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn stack() -> Vec<ModifierData> {
        let arm = builtin_type_info(modifier_type::ARMATURE).unwrap();
        let sub = builtin_type_info(modifier_type::SUBSURF).unwrap();
        vec![
            ModifierData::new(modifier_type::ARMATURE, &arm),
            ModifierData::new(modifier_type::SUBSURF, &sub),
        ]
    }
    #[test]
    fn new_defaults_and_unique_name() {
        let s = stack();
        assert_eq!(s[0].mode & MODE_REALTIME, MODE_REALTIME);
        assert_eq!(s[0].name, "Armature");
        assert_eq!(unique_name(&s, 1, "Armature"), "Armature.001");
        assert_eq!(type_panel_id(&builtin_type_info(1).unwrap()), "MOD_PT_subsurf");
    }
    #[test]
    fn cage_index_and_enabled() {
        let mut s = stack();
        s[0].mode |= MODE_ON_CAGE;
        let infos: Vec<_> = s.iter().map(|m| builtin_type_info(m.type_id)).collect();
        assert_eq!(get_cage_index(&s, &infos), (0, 1));
        assert!(s[0].is_enabled(infos[0].as_ref().unwrap(), MODE_REALTIME));
        s[0].mode |= MODE_DISABLE_TEMPORARY;
        assert!(!s[0].is_enabled(infos[0].as_ref().unwrap(), MODE_REALTIME));
    }
    #[test]
    fn uid_and_pin_last_insert() {
        let mut s = stack();
        let uid = persistent_uid_init(&s, "Armature", None);
        assert!(uid > 0);
        s[0].persistent_uid = uid;
        s[1].persistent_uid = persistent_uid_init(&s, "Subdivision Surface", None);
        assert!(persistent_uids_are_valid(&s));
        s[1].flag |= FLAG_PIN_LAST;
        let hook_info = builtin_type_info(modifier_type::HOOK).unwrap();
        add_at_end_if_possible(
            &mut s,
            ModifierData::new(modifier_type::HOOK, &hook_info),
            &builtin_type_info,
        );
        // Hook requires original data: inserted after leading deform run,
        // before the pinned subsurf.
        assert_eq!(s[1].type_id, modifier_type::HOOK);
        assert_eq!(s[2].type_id, modifier_type::SUBSURF);
    }
    #[test]
    fn data_masks_accumulate_and_drop_orco() {
        let s = stack();
        let infos: Vec<_> = s.iter().map(|m| builtin_type_info(m.type_id)).collect();
        let required = [
            DataMask { vmask: CD_MASK_ORCO, ..Default::default() },
            DataMask { vmask: 0b10, ..Default::default() },
        ];
        let mut final_mask = DataMask::default();
        let masks = calc_data_masks(&s, &infos, &required, MODE_REALTIME, &mut final_mask);
        // Armature is deform, so ORCO survives and accumulates.
        assert_eq!(masks[0].vmask, CD_MASK_ORCO | 0b10);
    }
}

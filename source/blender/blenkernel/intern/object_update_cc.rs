//! Evaluated-object update steps driven by the dependency graph.
//!
//! Transform evaluation (local, parent, constraints hook, final
//! inverse/negative-scale), data-update dispatch by object type,
//! particle-system housekeeping, sync back to the original object,
//! batch-cache dirty tagging, base-flag evaluation and update stamps.
//! The per-type data evaluators and solvers themselves belong to other
//! subsystems; here dispatch returns explicit [`EvalAction`]s and the
//! state transitions around them are performed for real.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/object_update.cc";
pub const ORIGINAL_LINES: usize = 505;
pub const STATUS: &str = "written-partial: depsgraph runtime, per-type data evaluators (mesh/armature/curve/lattice/curves/pointcloud/volume/grease-pencil/metaball), constraint and particle solvers, geometry-set/modifier evaluation, and GPU batch caches omitted (dispatch and state logic implemented)";

// Object types (DNA_object_types.h).
pub const OB_EMPTY: i16 = 0;
pub const OB_MESH: i16 = 1;
pub const OB_CURVES_LEGACY: i16 = 2;
pub const OB_SURF: i16 = 3;
pub const OB_FONT: i16 = 4;
pub const OB_MBALL: i16 = 5;
pub const OB_LATTICE: i16 = 22;
pub const OB_ARMATURE: i16 = 25;
pub const OB_CURVES: i16 = 27;
pub const OB_POINTCLOUD: i16 = 28;
pub const OB_VOLUME: i16 = 29;
pub const OB_GREASE_PENCIL: i16 = 30;

// Transform flags (DNA_object_types.h).
pub const OB_NEG_SCALE: i32 = 1 << 2;
pub const OB_DUPLIVERTS: i32 = 1 << 4;
pub const OB_DUPLICOLLECTION: i32 = 1 << 8;
pub const OB_DUPLIFACES: i32 = 1 << 9;
pub const OB_DUPLIPARTS: i32 = 1 << 11;
pub const OB_DUPLI: i32 = OB_DUPLIVERTS | OB_DUPLICOLLECTION | OB_DUPLIFACES | OB_DUPLIPARTS;
pub const PARTYPE_MASK: i32 = (1 << 4) - 1;
pub const PARSKEL: i32 = 4;

// Modes (DNA_object_enums.h).
pub const OB_MODE_EDIT: i32 = 1 << 0;
pub const OB_MODE_PARTICLE_EDIT: i32 = 1 << 5;

// Base flags (DNA_layer_types.h).
pub const BASE_SELECTED: i32 = 1 << 0;
pub const BASE_ENABLED_AND_MAYBE_VISIBLE_IN_VIEWPORT: i32 = 1 << 1;
pub const BASE_SELECTABLE: i32 = 1 << 2;
pub const BASE_FROM_SET: i32 = 1 << 5;
pub const BASE_ENABLED_VIEWPORT: i32 = 1 << 6;
pub const BASE_ENABLED_RENDER: i32 = 1 << 7;

// Evaluation modes (DEG_depsgraph.hh).
pub const DAG_EVAL_VIEWPORT: i32 = 0;
pub const DAG_EVAL_RENDER: i32 = 1;

// Modifier modes / apply flags (DNA_modifier_types.h, BKE_modifier.hh).
pub const MODIFIER_MODE_REALTIME: i32 = 1 << 0;
pub const MODIFIER_MODE_RENDER: i32 = 1 << 1;
pub const MOD_APPLY_RENDER: i32 = 1 << 0;
pub const MOD_APPLY_USECACHE: i32 = 1 << 1;

// Particle constants (DNA_particle_types.h).
pub const PART_DRAW_OB: i32 = 7;
pub const PART_DRAW_GR: i32 = 8;
pub const PART_DRAW_REND: i32 = 10;
pub const PSYS_DELETE: i32 = 1 << 8;

// Custom-data masks (DNA_customdata_types.h type numbers; bare-mesh
// mask composition from BKE_customdata).
pub const CD_MASK_MDEFORMVERT: u64 = 1 << 2;
pub const CD_MASK_ORCO: u64 = 1 << 14;
pub const CD_MASK_PROP_ALL: u64 = (1 << 10)      // float
    | (1u64 << 52)                              // quaternion
    | (1u64 << 48)                              // float3
    | (1u64 << 49)                              // float2
    | (1u64 << 24)                              // float4
    | (1 << 11)                                 // int32
    | (1u64 << 47)                              // color
    | (1 << 12)                                 // string
    | (1 << 17)                                 // byte color
    | (1u64 << 50)                              // bool
    | (1u64 << 45)                              // int8
    | (1 << 22)                                 // int16 2d
    | (1u64 << 46)                              // int32 2d
    | (1 << 20); // float4x4

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CustomDataMeshMasks {
    pub vmask: u64,
    pub emask: u64,
    pub fmask: u64,
    pub pmask: u64,
    pub lmask: u64,
}

impl CustomDataMeshMasks {
    pub const BAREMESH: Self = Self {
        vmask: 1u64 << 48,
        emask: 1u64 << 46,
        fmask: 0,
        pmask: 0,
        lmask: 1 << 11,
    };
    pub fn update(&mut self, other: &Self) {
        self.vmask |= other.vmask;
        self.emask |= other.emask;
        self.fmask |= other.fmask;
        self.pmask |= other.pmask;
        self.lmask |= other.lmask;
    }
}

/// Column-major 4x4 matrix; translation lives in column 3.
pub type Mat4 = [[f32; 4]; 4];
pub const MAT4_IDENTITY: Mat4 = [
    [1.0, 0.0, 0.0, 0.0],
    [0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0],
    [0.0, 0.0, 0.0, 1.0],
];

pub fn mat4_mul(a: &Mat4, b: &Mat4) -> Mat4 {
    let mut out = [[0.0f32; 4]; 4];
    for col in 0..4 {
        for row in 0..4 {
            out[col][row] = (0..4).map(|k| a[k][row] * b[col][k]).sum();
        }
    }
    out
}

pub fn mat4_from_loc_quat_scale(loc: [f32; 3], quat: [f32; 4], scale: [f32; 3]) -> Mat4 {
    let [w, x, y, z] = normalize_quat(quat);
    let rot = [
        [1.0 - 2.0 * (y * y + z * z), 2.0 * (x * y + w * z), 2.0 * (x * z - w * y)],
        [2.0 * (x * y - w * z), 1.0 - 2.0 * (x * x + z * z), 2.0 * (y * z + w * x)],
        [2.0 * (x * z + w * y), 2.0 * (y * z - w * x), 1.0 - 2.0 * (x * x + y * y)],
    ];
    let mut out = MAT4_IDENTITY;
    for col in 0..3 {
        for row in 0..3 {
            out[col][row] = rot[col][row] * scale[col];
        }
    }
    out[3] = [loc[0], loc[1], loc[2], 1.0];
    out
}

pub fn normalize_quat(quat: [f32; 4]) -> [f32; 4] {
    let len = quat.iter().map(|v| v * v).sum::<f32>().sqrt();
    if len == 0.0 {
        [1.0, 0.0, 0.0, 0.0]
    } else {
        quat.map(|v| v / len)
    }
}

/// Safe inverse: singular matrices yield identity, as upstream.
pub fn mat4_invert_safe(m: &Mat4) -> Mat4 {
    // Gauss-Jordan on the augmented matrix.
    let mut a = [[0.0f32; 8]; 4];
    for row in 0..4 {
        for col in 0..4 {
            a[row][col] = m[col][row];
        }
        a[row][4 + row] = 1.0;
    }
    for col in 0..4 {
        let pivot = (col..4).max_by(|&r1, &r2| {
            a[r1][col].abs().partial_cmp(&a[r2][col].abs()).unwrap_or(std::cmp::Ordering::Equal)
        });
        let Some(pivot) = pivot.filter(|&p| a[p][col].abs() > 1e-12) else {
            return MAT4_IDENTITY;
        };
        a.swap(col, pivot);
        let inv = 1.0 / a[col][col];
        for v in &mut a[col] {
            *v *= inv;
        }
        for row in 0..4 {
            if row != col {
                let factor = a[row][col];
                if factor != 0.0 {
                    for k in 0..8 {
                        let pivot_value = a[col][k];
                        a[row][k] -= factor * pivot_value;
                    }
                }
            }
        }
    }
    let mut out = MAT4_IDENTITY;
    for row in 0..4 {
        for col in 0..4 {
            out[col][row] = a[row][4 + col];
        }
    }
    out
}

pub fn mat4_determinant3(m: &Mat4) -> f32 {
    let (a, b, c) = (m[0], m[1], m[2]);
    a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0])
        + a[2] * (b[0] * c[1] - b[1] * c[0])
}

pub fn mat4_is_negative(m: &Mat4) -> bool {
    mat4_determinant3(m) < 0.0
}

#[derive(Clone, Debug, PartialEq)]
pub struct ParticleSystem {
    pub flag: i32,
    pub enabled: bool,
    pub draw_as: i32,
    pub render_as: i32,
    pub has_instance_object: bool,
    pub has_instance_collection: bool,
    pub imat: Mat4,
    pub batch_dirty: bool,
}
impl Default for ParticleSystem {
    fn default() -> Self {
        Self {
            flag: 0,
            enabled: true,
            draw_as: PART_DRAW_REND,
            render_as: PART_DRAW_OB,
            has_instance_object: false,
            has_instance_collection: false,
            imat: MAT4_IDENTITY,
            batch_dirty: false,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Modifier {
    pub modifier_type: i32,
    pub name: String,
    pub mode: i32,
    pub error: Option<String>,
    pub has_geometry_set_callback: bool,
}

#[derive(Clone, Debug)]
pub struct Object {
    pub name: String,
    pub object_type: i16,
    pub mode: i32,
    pub transflag: i32,
    pub flag: i32,
    pub base_flag: i32,
    pub base_local_view_bits: u64,
    pub local_collections_bits: u64,
    pub loc: [f32; 3],
    pub quat: [f32; 4],
    pub scale: [f32; 3],
    pub parentinv: Mat4,
    pub constinv: Mat4,
    pub partype: i32,
    pub has_parent: bool,
    pub parent_object_to_world: Mat4,
    pub parent_matrix: Mat4,
    pub constraint_count: usize,
    pub object_to_world: Mat4,
    pub world_to_object: Mat4,
    pub parent_display_origin: [f32; 3],
    pub derived_caches_cleared: bool,
    pub geometry_component_types: Vec<u16>,
    pub contained_geometry_types: u16,
    pub bounds_eval: Option<([f32; 3], [f32; 3])>,
    pub instance_collection: Option<String>,
    pub geometry_set_has_collection_instance: bool,
    pub modifiers: Vec<Modifier>,
    pub modifier_errors_cleared: bool,
    pub particle_systems: Vec<ParticleSystem>,
    pub last_update_transform: u64,
    pub last_update_geometry: u64,
    pub last_update_shading: u64,
    pub light_linking_evaluated: bool,
    pub data_is_owned_eval: bool,
    pub has_evaluated_mesh: bool,
}

impl Object {
    pub fn new(name: &str, object_type: i16) -> Self {
        Self {
            name: name.to_owned(),
            object_type,
            mode: 0,
            transflag: 0,
            flag: 0,
            base_flag: 0,
            base_local_view_bits: 0,
            local_collections_bits: 0,
            loc: [0.0; 3],
            quat: [1.0, 0.0, 0.0, 0.0],
            scale: [1.0; 3],
            parentinv: MAT4_IDENTITY,
            constinv: MAT4_IDENTITY,
            partype: 0,
            has_parent: false,
            parent_object_to_world: MAT4_IDENTITY,
            parent_matrix: MAT4_IDENTITY,
            constraint_count: 0,
            object_to_world: MAT4_IDENTITY,
            world_to_object: MAT4_IDENTITY,
            parent_display_origin: [0.0; 3],
            derived_caches_cleared: false,
            geometry_component_types: Vec::new(),
            contained_geometry_types: 0,
            bounds_eval: None,
            instance_collection: None,
            geometry_set_has_collection_instance: false,
            modifiers: Vec::new(),
            modifier_errors_cleared: false,
            particle_systems: Vec::new(),
            last_update_transform: 0,
            last_update_geometry: 0,
            last_update_shading: 0,
            light_linking_evaluated: false,
            data_is_owned_eval: false,
            has_evaluated_mesh: false,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EvalAction {
    EmptyGeometrySet { collection_instance: bool, modifiers_applied: Vec<String> },
    MeshData { masks: CustomDataMeshMasks },
    ArmaturePose,
    MetaballData,
    CurveDisplist { for_render: bool },
    LatticeModifiers,
    CurvesData,
    PointCloudData,
    VolumeData,
    GreasePencilData,
    ParticleSystem { index: usize, use_render_params: bool },
    ParticleSystemDeleted { index: usize },
    Constraints { count: usize },
    PointCacheReset,
    BatchCacheDirty(BatchCacheTarget),
    SelectBatchCacheDirty(BatchCacheTarget),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BatchCacheTarget {
    Mesh,
    Lattice,
    Curve,
    EvaluatedMesh,
    Curves,
    PointCloud,
    Volume,
    GreasePencil,
    Particle,
}

pub fn object_eval_reset(object: &mut Object) {
    object.derived_caches_cleared = true;
    object.geometry_component_types.clear();
    object.contained_geometry_types = 0;
}

pub fn object_eval_local_transform(object: &mut Object) {
    object.object_to_world = mat4_from_loc_quat_scale(object.loc, object.quat, object.scale);
}

pub fn object_eval_parent(object: &mut Object) {
    let local = object.object_to_world;
    let total = mat4_mul(&object.parent_matrix, &object.parentinv);
    object.object_to_world = mat4_mul(&total, &local);
    object.parent_display_origin = if object.partype & PARTYPE_MASK == PARSKEL {
        [object.parent_object_to_world[3][0], object.parent_object_to_world[3][1], object.parent_object_to_world[3][2]]
    } else {
        [object.parent_matrix[3][0], object.parent_matrix[3][1], object.parent_matrix[3][2]]
    };
}

/// Constraint solving itself is external; the caller applies the
/// returned action with its solver and writes back the matrix.
pub fn object_eval_constraints(object: &Object) -> Option<EvalAction> {
    if object.constraint_count > 0 {
        Some(EvalAction::Constraints { count: object.constraint_count })
    } else {
        None
    }
}

pub fn object_eval_transform_final(object: &mut Object, update_count: u64) {
    object.world_to_object = mat4_invert_safe(&object.object_to_world);
    if mat4_is_negative(&object.object_to_world) {
        object.transflag |= OB_NEG_SCALE;
    } else {
        object.transflag &= !OB_NEG_SCALE;
    }
    object.last_update_transform = update_count;
}

pub fn object_eval_uber_transform(_object: &mut Object) {}

fn empty_object_apply_modifiers(object: &mut Object, eval_mode: i32) -> Vec<String> {
    let use_render = eval_mode == DAG_EVAL_RENDER;
    let required_mode = if use_render { MODIFIER_MODE_RENDER } else { MODIFIER_MODE_REALTIME };
    let _apply_flag = if use_render { MOD_APPLY_RENDER } else { MOD_APPLY_USECACHE };
    object.modifier_errors_cleared = true;
    for modifier in &mut object.modifiers {
        modifier.error = None;
    }
    object
        .modifiers
        .iter()
        .filter(|m| m.mode & required_mode != 0 && m.has_geometry_set_callback)
        .map(|m| m.name.clone())
        .collect()
}

fn empty_object_update(object: &mut Object, eval_mode: i32) -> EvalAction {
    object.derived_caches_cleared = true;
    let collection_instance = object.instance_collection.is_some();
    object.geometry_set_has_collection_instance = collection_instance;
    let modifiers_applied = empty_object_apply_modifiers(object, eval_mode);
    EvalAction::EmptyGeometrySet { collection_instance, modifiers_applied }
}

/// Dispatch the data update for `object`, performing the surrounding
/// state changes (particle housekeeping, contained-type bits, bounds
/// caching for the active graph).
pub fn object_handle_data_update(
    object: &mut Object,
    eval_mode: i32,
    scene_masks: CustomDataMeshMasks,
    depsgraph_is_active: bool,
    evaluated_bounds: Option<([f32; 3], [f32; 3])>,
    original_bounds: Option<&mut Option<([f32; 3], [f32; 3])>>,
) -> Vec<EvalAction> {
    let mut actions = Vec::new();
    match object.object_type {
        OB_EMPTY => actions.push(empty_object_update(object, eval_mode)),
        OB_MESH => {
            let mut masks = scene_masks;
            masks.update(&CustomDataMeshMasks::BAREMESH);
            masks.vmask |= CD_MASK_PROP_ALL | CD_MASK_MDEFORMVERT;
            masks.emask |= CD_MASK_PROP_ALL;
            masks.fmask |= CD_MASK_PROP_ALL;
            masks.pmask |= CD_MASK_PROP_ALL;
            masks.lmask |= CD_MASK_PROP_ALL;
            if eval_mode == DAG_EVAL_RENDER {
                masks.vmask |= CD_MASK_ORCO;
            }
            actions.push(EvalAction::MeshData { masks });
        }
        OB_ARMATURE => actions.push(EvalAction::ArmaturePose),
        OB_MBALL => actions.push(EvalAction::MetaballData),
        OB_CURVES_LEGACY | OB_SURF | OB_FONT => {
            actions.push(EvalAction::CurveDisplist { for_render: eval_mode == DAG_EVAL_RENDER });
        }
        OB_LATTICE => actions.push(EvalAction::LatticeModifiers),
        OB_CURVES => actions.push(EvalAction::CurvesData),
        OB_POINTCLOUD => actions.push(EvalAction::PointCloudData),
        OB_VOLUME => actions.push(EvalAction::VolumeData),
        OB_GREASE_PENCIL => actions.push(EvalAction::GreasePencilData),
        _ => {}
    }

    if object.mode & OB_MODE_EDIT == 0 && !object.particle_systems.is_empty() {
        let use_render_params = eval_mode == DAG_EVAL_RENDER;
        object.transflag &= !OB_DUPLIPARTS;
        let mut index = 0;
        while index < object.particle_systems.len() {
            let psys = &object.particle_systems[index];
            if psys.enabled {
                if (psys.draw_as == PART_DRAW_REND || use_render_params)
                    && ((psys.render_as == PART_DRAW_OB && psys.has_instance_object)
                        || (psys.render_as == PART_DRAW_GR && psys.has_instance_collection))
                {
                    object.transflag |= OB_DUPLIPARTS;
                }
                actions.push(EvalAction::ParticleSystem { index, use_render_params });
                index += 1;
            } else if psys.flag & PSYS_DELETE != 0 {
                object.particle_systems.remove(index);
                actions.push(EvalAction::ParticleSystemDeleted { index });
            } else {
                index += 1;
            }
        }
    }

    object.contained_geometry_types = 0;
    for &component_type in &object.geometry_component_types {
        if component_type < 16 {
            object.contained_geometry_types |= 1u16 << component_type;
        }
    }
    if depsgraph_is_active {
        if let Some(bounds_slot) = original_bounds {
            *bounds_slot = evaluated_bounds;
        }
    }
    actions
}

/// Copy evaluated state back to the original object (active graph only).
pub fn object_sync_to_original(
    evaluated: &Object,
    original: &mut Object,
    depsgraph_is_active: bool,
) {
    if !depsgraph_is_active {
        return;
    }
    original.base_flag = evaluated.base_flag;
    original.base_local_view_bits = evaluated.base_local_view_bits;
    for (eval_psys, orig_psys) in evaluated
        .particle_systems
        .iter()
        .zip(original.particle_systems.iter_mut())
    {
        orig_psys.imat = eval_psys.imat;
    }
    original.object_to_world = evaluated.object_to_world;
    original.world_to_object = evaluated.world_to_object;
    original.constinv = evaluated.constinv;
    original.transflag = evaluated.transflag;
    original.flag = evaluated.flag;
    for (eval_md, orig_md) in evaluated.modifiers.iter().zip(original.modifiers.iter_mut()) {
        debug_assert_eq!(eval_md.modifier_type, orig_md.modifier_type);
        debug_assert_eq!(eval_md.name, orig_md.name);
        orig_md.error = eval_md.error.clone();
    }
}

pub fn object_batch_cache_dirty_tag(object: &Object) -> Option<EvalAction> {
    let target = match object.object_type {
        OB_MESH => BatchCacheTarget::Mesh,
        OB_LATTICE => BatchCacheTarget::Lattice,
        OB_CURVES_LEGACY | OB_SURF | OB_FONT => BatchCacheTarget::Curve,
        OB_MBALL => {
            if !object.has_evaluated_mesh {
                return None;
            }
            BatchCacheTarget::EvaluatedMesh
        }
        OB_CURVES => BatchCacheTarget::Curves,
        OB_POINTCLOUD => BatchCacheTarget::PointCloud,
        OB_VOLUME => BatchCacheTarget::Volume,
        OB_GREASE_PENCIL => BatchCacheTarget::GreasePencil,
        _ => return None,
    };
    Some(EvalAction::BatchCacheDirty(target))
}

pub fn object_eval_uber_data(
    object: &mut Object,
    eval_mode: i32,
    scene_masks: CustomDataMeshMasks,
    update_count: u64,
) -> Vec<EvalAction> {
    debug_assert_ne!(object.object_type, OB_ARMATURE);
    let mut actions = object_handle_data_update(object, eval_mode, scene_masks, false, None, None);
    if let Some(tag) = object_batch_cache_dirty_tag(object) {
        actions.push(tag);
    }
    object.last_update_geometry = update_count;
    actions
}

pub fn object_eval_ptcache_reset(_object: &Object) -> EvalAction {
    EvalAction::PointCacheReset
}

/// Full transform chain: local, parent, constraints, final.
pub fn object_eval_transform_all(object: &mut Object, update_count: u64) -> Vec<EvalAction> {
    object_eval_local_transform(object);
    if object.has_parent {
        object_eval_parent(object);
    }
    let mut actions = Vec::new();
    if let Some(action) = object_eval_constraints(object) {
        actions.push(action);
    }
    object_eval_uber_transform(object);
    object_eval_transform_final(object, update_count);
    actions
}

/// ID type codes are the two-letter DNA prefixes packed big-endian.
pub fn object_data_select_update(id_type_code: &[u8; 2]) -> Option<EvalAction> {
    let target = match id_type_code {
        b"ME" => BatchCacheTarget::Mesh,
        b"CU" => BatchCacheTarget::Curve,
        b"LT" => BatchCacheTarget::Lattice,
        _ => return None,
    };
    Some(EvalAction::SelectBatchCacheDirty(target))
}

pub fn object_select_update(object: &Object, data_id_type_code: &[u8; 2]) -> Option<EvalAction> {
    // Mesh data not owned by the evaluated object needs the input mesh
    // lock upstream; the dispatch result is the same either way.
    let _needs_input_lock = object.object_type == OB_MESH && !object.data_is_owned_eval;
    object_data_select_update(data_id_type_code)
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Base {
    pub flag: i32,
    pub local_view_bits: u64,
    pub local_collections_bits: u64,
}

/// Evaluate base flags onto the object, with the render visibility
/// fix-up and set-object restrictions. Returns the flag word to copy
/// back to the original base when the graph is active.
pub fn object_eval_base_flags(
    object: &mut Object,
    base: &mut Base,
    eval_mode: i32,
    is_from_set: bool,
    depsgraph_is_active: bool,
    is_evaluated_view_layer: bool,
) -> Option<i32> {
    if eval_mode == DAG_EVAL_RENDER {
        if base.flag & BASE_ENABLED_RENDER != 0 {
            base.flag |= BASE_ENABLED_AND_MAYBE_VISIBLE_IN_VIEWPORT;
        } else {
            base.flag &= !BASE_ENABLED_AND_MAYBE_VISIBLE_IN_VIEWPORT;
        }
    }
    object.base_flag = base.flag;
    if is_from_set {
        object.base_flag |= BASE_FROM_SET;
        object.base_flag &= !(BASE_SELECTED | BASE_SELECTABLE);
    }
    object.base_local_view_bits = base.local_view_bits;
    object.local_collections_bits = base.local_collections_bits;
    if object.mode == OB_MODE_PARTICLE_EDIT {
        for psys in &mut object.particle_systems {
            psys.batch_dirty = true;
        }
    }
    if depsgraph_is_active && is_evaluated_view_layer {
        Some(base.flag)
    } else {
        None
    }
}

pub fn object_eval_light_linking(object: &mut Object) {
    object.light_linking_evaluated = true;
}

pub fn object_eval_shading(object: &mut Object, update_count: u64) {
    object.last_update_shading = update_count;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transform_chain_with_parent_and_negative_scale() {
        let mut object = Object::new("Child", OB_MESH);
        object.loc = [1.0, 0.0, 0.0];
        object.scale = [-1.0, 1.0, 1.0];
        object.has_parent = true;
        object.parent_matrix = mat4_from_loc_quat_scale([0.0, 2.0, 0.0], [1.0, 0.0, 0.0, 0.0], [1.0; 3]);
        object_eval_transform_all(&mut object, 42);
        assert_eq!(object.object_to_world[3], [1.0, 2.0, 0.0, 1.0]);
        assert!(object.transflag & OB_NEG_SCALE != 0);
        assert_eq!(object.last_update_transform, 42);
        let round_trip = mat4_mul(&object.world_to_object, &object.object_to_world);
        for col in 0..4 {
            for row in 0..4 {
                assert!((round_trip[col][row] - MAT4_IDENTITY[col][row]).abs() < 1e-5);
            }
        }
    }

    #[test]
    fn mesh_masks_gain_prop_and_render_orco() {
        let mut object = Object::new("Mesh", OB_MESH);
        let actions = object_handle_data_update(
            &mut object,
            DAG_EVAL_RENDER,
            CustomDataMeshMasks::default(),
            false,
            None,
            None,
        );
        match &actions[0] {
            EvalAction::MeshData { masks } => {
                assert!(masks.vmask & CD_MASK_MDEFORMVERT != 0);
                assert!(masks.vmask & CD_MASK_ORCO != 0);
                assert!(masks.emask & CD_MASK_PROP_ALL == CD_MASK_PROP_ALL);
            }
            other => panic!("unexpected action {other:?}"),
        }
    }

    #[test]
    fn particle_housekeeping_sets_dupli_flag_and_deletes() {
        let mut object = Object::new("Emitter", OB_MESH);
        object.particle_systems = vec![
            ParticleSystem { has_instance_object: true, ..Default::default() },
            ParticleSystem { enabled: false, flag: PSYS_DELETE, ..Default::default() },
            ParticleSystem { enabled: false, ..Default::default() },
        ];
        let actions = object_handle_data_update(
            &mut object,
            DAG_EVAL_VIEWPORT,
            CustomDataMeshMasks::default(),
            false,
            None,
            None,
        );
        assert!(object.transflag & OB_DUPLIPARTS != 0);
        assert_eq!(object.particle_systems.len(), 2);
        assert!(actions.iter().any(|a| matches!(a, EvalAction::ParticleSystemDeleted { .. })));
    }

    #[test]
    fn empty_collection_instance_and_modifier_filtering() {
        let mut object = Object::new("Empty", OB_EMPTY);
        object.instance_collection = Some("Collection".to_owned());
        object.modifiers = vec![
            Modifier {
                modifier_type: 1,
                name: "Nodes".to_owned(),
                mode: MODIFIER_MODE_REALTIME,
                error: Some("old".to_owned()),
                has_geometry_set_callback: true,
            },
            Modifier {
                modifier_type: 2,
                name: "RenderOnly".to_owned(),
                mode: MODIFIER_MODE_RENDER,
                error: None,
                has_geometry_set_callback: true,
            },
        ];
        let actions = object_handle_data_update(
            &mut object,
            DAG_EVAL_VIEWPORT,
            CustomDataMeshMasks::default(),
            false,
            None,
            None,
        );
        match &actions[0] {
            EvalAction::EmptyGeometrySet { collection_instance, modifiers_applied } => {
                assert!(*collection_instance);
                assert_eq!(modifiers_applied, &vec!["Nodes".to_owned()]);
            }
            other => panic!("unexpected action {other:?}"),
        }
        assert!(object.modifiers[0].error.is_none());
    }

    #[test]
    fn sync_to_original_and_base_flags() {
        let mut evaluated = Object::new("Ob", OB_MESH);
        evaluated.base_flag = BASE_SELECTED;
        evaluated.transflag = OB_NEG_SCALE;
        let mut original = Object::new("Ob", OB_MESH);
        object_sync_to_original(&evaluated, &mut original, false);
        assert_eq!(original.base_flag, 0);
        object_sync_to_original(&evaluated, &mut original, true);
        assert_eq!(original.base_flag, BASE_SELECTED);
        assert_eq!(original.transflag, OB_NEG_SCALE);

        let mut base = Base {
            flag: BASE_ENABLED_RENDER | BASE_SELECTED | BASE_SELECTABLE,
            local_view_bits: 3,
            local_collections_bits: 5,
        };
        let copied = object_eval_base_flags(&mut original, &mut base, DAG_EVAL_RENDER, true, true, true);
        assert!(original.base_flag & BASE_FROM_SET != 0);
        assert!(original.base_flag & BASE_SELECTED == 0);
        assert!(original.base_flag & BASE_ENABLED_AND_MAYBE_VISIBLE_IN_VIEWPORT != 0);
        assert_eq!(copied, Some(base.flag));
    }

    #[test]
    fn batch_cache_and_select_dispatch() {
        let mut mball = Object::new("Meta", OB_MBALL);
        assert!(object_batch_cache_dirty_tag(&mball).is_none());
        mball.has_evaluated_mesh = true;
        assert_eq!(
            object_batch_cache_dirty_tag(&mball),
            Some(EvalAction::BatchCacheDirty(BatchCacheTarget::EvaluatedMesh))
        );
        assert_eq!(
            object_data_select_update(b"ME"),
            Some(EvalAction::SelectBatchCacheDirty(BatchCacheTarget::Mesh))
        );
        assert!(object_data_select_update(b"OB").is_none());
    }
}

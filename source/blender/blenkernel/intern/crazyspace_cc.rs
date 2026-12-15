//! Rust port of upstream Blender file `source/blender/blenkernel/intern/crazyspace.cc` (commit 7d892b4e).
//! "Crazy space": per-vertex deformation matrices/quaternions that map
//! sculpt/edit displacements between original and modifier-deformed space,
//! plus evaluated curves/grease-pencil deformation lookup.
//!
//! Matrices are Blender column-major (`m[col][row]`); quaternions are
//! `[w, x, y, z]`. Modifier evaluation itself is supplied by the caller as
//! callbacks (upstream calls through `ModifierTypeInfo`); the selection,
//! ordering and counting logic around those calls is ported faithfully.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/crazyspace.cc";
pub const ORIGINAL_LINES: u32 = 750;
pub const STATUS: &str = "written-partial: depsgraph/evaluated-object fetching, BMesh and modifier internals reduced to caller-supplied positions/faces/callbacks; cage re-evaluation and ID tagging are caller closures; geometry-set/edit-hint types reduced to plain structs with the same selection logic";

pub type Vec3 = [f32; 3];
pub type Quat = [f32; 4];
pub type Mat3 = [[f32; 3]; 3];
pub const MAT3_IDENTITY: Mat3 = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
pub const QUAT_IDENTITY: Quat = [1.0, 0.0, 0.0, 0.0];

fn sub(a: Vec3, b: Vec3) -> Vec3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn normalize(v: Vec3) -> (Vec3, f32) {
    let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    if len > 0.0 { ([v[0] / len, v[1] / len, v[2] / len], len) } else { (v, 0.0) }
}
pub fn mat3_mul_vec(m: &Mat3, v: Vec3) -> Vec3 {
    [
        m[0][0] * v[0] + m[1][0] * v[1] + m[2][0] * v[2],
        m[0][1] * v[0] + m[1][1] * v[1] + m[2][1] * v[2],
        m[0][2] * v[0] + m[1][2] * v[1] + m[2][2] * v[2],
    ]
}
/// `mul_m3_m3m3(r, a, b)`: r = a * b.
pub fn mat3_mul(a: &Mat3, b: &Mat3) -> Mat3 {
    let mut r = [[0.0; 3]; 3];
    for i in 0..3 {
        r[i] = mat3_mul_vec(a, b[i]);
    }
    r
}
pub fn mat3_determinant(m: &Mat3) -> f32 {
    m[0][0] * (m[1][1] * m[2][2] - m[2][1] * m[1][2])
        - m[1][0] * (m[0][1] * m[2][2] - m[2][1] * m[0][2])
        + m[2][0] * (m[0][1] * m[1][2] - m[1][1] * m[0][2])
}
/// `invert_m3_m3`; `None` when singular (upstream returns false).
pub fn mat3_invert(m: &Mat3) -> Option<Mat3> {
    let det = mat3_determinant(m);
    if det == 0.0 { return None; }
    let inv_det = 1.0 / det;
    // Cofactors, transposed into column-major storage.
    let c = |i: usize, j: usize| -> f32 {
        let (a, b) = ((i + 1) % 3, (i + 2) % 3);
        let (d, e) = ((j + 1) % 3, (j + 2) % 3);
        (m[a][d] * m[b][e] - m[b][d] * m[a][e]) * inv_det
    };
    Some([[c(0, 0), c(1, 0), c(2, 0)], [c(0, 1), c(1, 1), c(2, 1)], [c(0, 2), c(1, 2), c(2, 2)]])
}
pub fn quat_mul(a: Quat, b: Quat) -> Quat {
    [
        a[0] * b[0] - a[1] * b[1] - a[2] * b[2] - a[3] * b[3],
        a[0] * b[1] + a[1] * b[0] + a[2] * b[3] - a[3] * b[2],
        a[0] * b[2] - a[1] * b[3] + a[2] * b[0] + a[3] * b[1],
        a[0] * b[3] + a[1] * b[2] - a[2] * b[1] + a[3] * b[0],
    ]
}
/// `sub_qt_qtqt(r, a, b)` = a * conjugate(b).
pub fn quat_sub(a: Quat, b: Quat) -> Quat { quat_mul(a, [-b[0], b[1], b[2], b[3]]) }
pub fn quat_to_mat3(q: Quat) -> Mat3 {
    let s = std::f32::consts::SQRT_2;
    let (q0, q1, q2, q3) = (s * q[0], s * q[1], s * q[2], s * q[3]);
    let (qda, qdb, qdc) = (q0 * q1, q0 * q2, q0 * q3);
    let (qaa, qab, qac) = (q1 * q1, q1 * q2, q1 * q3);
    let (qbb, qbc, qcc) = (q2 * q2, q2 * q3, q3 * q3);
    [
        [1.0 - qbb - qcc, qdc + qab, -qdb + qac],
        [-qdc + qab, 1.0 - qaa - qcc, qda + qbc],
        [qdb + qac, -qda + qbc, 1.0 - qaa - qbb],
    ]
}
/// `tri_to_quat_ex` (blenlib): quaternion whose Z is `nor` and whose X
/// follows the v1->v2 edge projected into that frame.
pub fn tri_to_quat_ex(v1: Vec3, v2: Vec3, _v3: Vec3, nor: Vec3) -> Quat {
    let mut n = [nor[1], -nor[0], 0.0];
    n = normalize(n).0;
    if n[0] == 0.0 && n[1] == 0.0 { n[0] = 1.0; }
    let angle = -0.5 * nor[2].clamp(-1.0, 1.0).acos();
    let q1 = [angle.cos(), n[0] * angle.sin(), n[1] * angle.sin(), 0.0];
    let mat = quat_to_mat3(q1);
    let imat = mat3_invert(&mat).unwrap_or(MAT3_IDENTITY);
    let mut vec = mat3_mul_vec(&imat, sub(v2, v1));
    vec[2] = 0.0;
    vec = normalize(vec).0;
    let angle = 0.5 * vec[1].atan2(vec[0]);
    let q2 = [angle.cos(), 0.0, 0.0, angle.sin()];
    quat_mul(q1, q2)
}

/// `tan_calc_quat_v3`: tangent-frame quaternion of a vertex corner.
pub fn tan_calc_quat_v3(co_1: Vec3, co_2: Vec3, co_3: Vec3) -> Quat {
    let vec_u = sub(co_1, co_2);
    let vec_v = sub(co_1, co_3);
    let (nor, len) = normalize(cross(vec_u, vec_v));
    if len > f32::EPSILON {
        tri_to_quat_ex([0.0; 3], vec_u, vec_v, nor)
    } else {
        QUAT_IDENTITY
    }
}
/// `set_crazy_vertex_quat`: rotation taking original frame to deformed.
pub fn set_crazy_vertex_quat(
    co_1: Vec3, co_2: Vec3, co_3: Vec3, vd_1: Vec3, vd_2: Vec3, vd_3: Vec3,
) -> Quat {
    let q1 = tan_calc_quat_v3(co_1, co_2, co_3);
    let q2 = tan_calc_quat_v3(vd_1, vd_2, vd_3);
    quat_sub(q2, q1)
}

/// `BKE_crazyspace_set_quats_mesh`: first face corner touching each vertex
/// defines its crazy-space quaternion. `faces` are corner-vertex lists;
/// `origcos` empty means use `positions`.
pub fn bke_crazyspace_set_quats_mesh(
    positions: &[Vec3],
    origcos: &[Vec3],
    mappedcos: &[Vec3],
    faces: &[Vec<usize>],
    quats: &mut [Quat],
) {
    let pos: &[Vec3] = if origcos.is_empty() { positions } else { origcos };
    let mut tagged = vec![false; pos.len()];
    for face in faces {
        let n = face.len();
        for (i, &vert) in face.iter().enumerate() {
            if vert >= tagged.len() || tagged[vert] { continue; }
            let vert_prev = face[(i + n - 1) % n];
            let vert_next = face[(i + 1) % n];
            if vert < quats.len() {
                quats[vert] = set_crazy_vertex_quat(
                    pos[vert], pos[vert_next], pos[vert_prev],
                    mappedcos[vert], mappedcos[vert_next], mappedcos[vert_prev],
                );
            }
            tagged[vert] = true;
        }
    }
}

/// `BKE_crazyspace_set_quats_editmesh`: like the mesh variant, skipping
/// hidden vertices and (with `use_select`) unselected ones. Vertices never
/// reached keep their incoming quaternion (upstream leaves them untouched).
#[allow(clippy::too_many_arguments)]
pub fn bke_crazyspace_set_quats_editmesh(
    vert_cos: &[Vec3],
    origcos: &[Vec3],
    mappedcos: &[Vec3],
    faces: &[Vec<usize>],
    hidden: &[bool],
    selected: &[bool],
    use_select: bool,
    quats: &mut [Quat],
) {
    let pos: &[Vec3] = if origcos.is_empty() { vert_cos } else { origcos };
    let mut tagged = vec![false; pos.len()];
    for face in faces {
        let n = face.len();
        for (i, &vert) in face.iter().enumerate() {
            if vert >= tagged.len() || tagged[vert] { continue; }
            if hidden.get(vert).copied().unwrap_or(false) { continue; }
            if use_select && !selected.get(vert).copied().unwrap_or(false) { continue; }
            let vert_prev = face[(i + n - 1) % n];
            let vert_next = face[(i + 1) % n];
            if vert < quats.len() {
                quats[vert] = set_crazy_vertex_quat(
                    pos[vert], pos[vert_next], pos[vert_prev],
                    mappedcos[vert], mappedcos[vert_next], mappedcos[vert_prev],
                );
            }
            tagged[vert] = true;
        }
    }
}

/* ---------------- Modifier stack model ---------------- */

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModifierKind {
    Subsurf,
    Multires,
    /// `ModifierTypeType::OnlyDeform`.
    OnlyDeform,
    Other,
}

/// `eModifierMode_DisableTemporary` bit.
pub const MODIFIER_MODE_DISABLE_TEMPORARY: u32 = 1 << 9;

pub struct CrazyModifier {
    pub kind: ModifierKind,
    pub mode: u32,
    /// `BKE_modifier_is_enabled(scene, md, eModifierMode_Realtime)`.
    pub enabled_realtime: bool,
    /// `editbmesh_modifier_is_enabled(...)` result, precomputed by caller
    /// (it also depends on whether an eval mesh exists yet; see
    /// `enabled_edit_with_mesh`).
    pub enabled_edit: bool,
    pub enabled_edit_with_mesh: bool,
    /// `mti->deform_matrices` / `deform_matrices_EM`.
    pub deform_matrices: Option<Box<dyn FnMut(&mut [Vec3], &mut [Mat3])>>,
    /// `mti->deform_verts`.
    pub deform_verts: Option<Box<dyn FnMut(&mut [Vec3])>>,
    /// `BKE_modifier_is_correctable_deformed`.
    pub correctable_deformed: bool,
}
impl CrazyModifier {
    pub fn new(kind: ModifierKind) -> Self {
        Self {
            kind,
            mode: 0,
            enabled_realtime: true,
            enabled_edit: true,
            enabled_edit_with_mesh: true,
            deform_matrices: None,
            deform_verts: None,
            correctable_deformed: kind == ModifierKind::OnlyDeform,
        }
    }
}

/// `modifiers_disable_subsurf_temporary`: toggle the temporary-disable bit
/// on subsurf modifiers up to and including `cage_index`.
pub fn modifiers_disable_subsurf_temporary(mods: &mut [CrazyModifier], cage_index: i32) -> bool {
    let mut changed = false;
    for (i, md) in mods.iter_mut().enumerate() {
        if i as i32 > cage_index { break; }
        if md.kind == ModifierKind::Subsurf {
            md.mode ^= MODIFIER_MODE_DISABLE_TEMPORARY;
            changed = true;
        }
    }
    changed
}

/// `BKE_crazyspace_get_mapped_editverts`: temporarily disable subsurf,
/// (re-evaluate if that changed anything), read cage coords, restore.
/// `reevaluate` stands for mesh_data_update, `cage_coords` for reading the
/// evaluated cage, `tag_update` for DEG_id_tag_update(ID_RECALC_GEOMETRY).
pub fn bke_crazyspace_get_mapped_editverts(
    mods: &mut [CrazyModifier],
    cage_index: i32,
    reevaluate: &mut dyn FnMut(),
    cage_coords: &dyn Fn() -> Vec<Vec3>,
    tag_update: &mut dyn FnMut(),
) -> Vec<Vec3> {
    if modifiers_disable_subsurf_temporary(mods, cage_index) {
        reevaluate();
    }
    let vertexcos = cage_coords();
    if modifiers_disable_subsurf_temporary(mods, cage_index) {
        tag_update();
    }
    vertexcos
}

/// `BKE_crazyspace_get_first_deform_matrices_editbmesh`.
/// Returns the number of correctable modifiers left after the leading
/// deform-matrix run; fills `deformmats`/`deformcos` when that run is
/// non-empty. `input_cos` are the edit-mesh vertex coords.
pub fn bke_crazyspace_get_first_deform_matrices_editbmesh(
    mods: &mut [CrazyModifier],
    cage_index: i32,
    input_cos: &[Vec3],
    deformmats: &mut Vec<Mat3>,
    deformcos: &mut Vec<Vec3>,
) -> i32 {
    let mut mesh_created = false;
    let mut i = 0usize;
    while i < mods.len() && (i as i32) <= cage_index {
        let md = &mut mods[i];
        let enabled = if mesh_created { md.enabled_edit_with_mesh } else { md.enabled_edit };
        if !enabled {
            i += 1;
            continue;
        }
        if md.kind == ModifierKind::OnlyDeform && md.deform_matrices.is_some() {
            if deformmats.is_empty() {
                mesh_created = true;
                *deformcos = input_cos.to_vec();
                *deformmats = vec![MAT3_IDENTITY; input_cos.len()];
            }
            if let Some(f) = md.deform_matrices.as_mut() {
                f(deformcos, deformmats);
            }
            i += 1;
        } else {
            break;
        }
    }
    let mut modifiers_left = 0;
    while i < mods.len() && (i as i32) <= cage_index {
        let md = &mods[i];
        let enabled = if mesh_created { md.enabled_edit_with_mesh } else { md.enabled_edit };
        if enabled && md.correctable_deformed {
            modifiers_left += 1;
        }
        i += 1;
    }
    modifiers_left
}

fn supports_deform_matrices(md: &CrazyModifier) -> bool {
    matches!(md.kind, ModifierKind::Subsurf | ModifierKind::Multires)
        || md.kind == ModifierKind::OnlyDeform
}
fn supports_deform(md: &CrazyModifier) -> bool { md.kind == ModifierKind::OnlyDeform }

/// Multires state relevant to sculpt crazy-space.
#[derive(Clone, Copy, Debug, Default)]
pub struct MultiresState {
    pub present: bool,
    pub sculptlvl: i32,
    pub use_sculpt_base_mesh: bool,
}

/// `BKE_sculpt_get_first_deform_matrices`.
pub fn bke_sculpt_get_first_deform_matrices(
    mods: &mut [CrazyModifier],
    is_sculpt_mode: bool,
    multires: MultiresState,
    input_cos: &[Vec3],
    deformmats: &mut Vec<Mat3>,
    deformcos: &mut Vec<Vec3>,
) -> i32 {
    let has_multires = multires.present && multires.sculptlvl > 0;
    let is_sculpt_base_mesh = multires.present && multires.use_sculpt_base_mesh;
    if is_sculpt_mode && has_multires && !is_sculpt_base_mesh {
        deformcos.clear();
        deformmats.clear();
        return 0;
    }
    let mut i = 0usize;
    while i < mods.len() {
        let md = &mut mods[i];
        if !md.enabled_realtime {
            i += 1;
            continue;
        }
        if is_sculpt_base_mesh && md.kind == ModifierKind::Multires {
            i += 1;
            continue;
        }
        if supports_deform_matrices(md) {
            if deformmats.is_empty() {
                *deformcos = input_cos.to_vec();
                *deformmats = vec![MAT3_IDENTITY; input_cos.len()];
            }
            if md.deform_matrices.is_some() {
                let f = md.deform_matrices.as_mut().unwrap();
                f(deformcos, deformmats);
                i += 1;
                continue;
            }
            // More complex handling continues in build_sculpt; stop here
            // (exiting on a non-deform modifier caused #71213 upstream).
            debug_assert!(supports_deform(md));
            break;
        }
        i += 1;
    }
    let mut modifiers_left = 0;
    while i < mods.len() {
        let md = &mods[i];
        if md.enabled_realtime && supports_deform(md) {
            modifiers_left += 1;
        }
        i += 1;
    }
    modifiers_left
}

/// `BKE_crazyspace_build_sculpt`.
#[allow(clippy::too_many_arguments)]
pub fn bke_crazyspace_build_sculpt(
    mods: &mut [CrazyModifier],
    is_sculpt_mode: bool,
    multires: MultiresState,
    positions: &[Vec3],
    faces: &[Vec<usize>],
    deformmats: &mut Vec<Mat3>,
    deformcos: &mut Vec<Vec3>,
) {
    let totleft = bke_sculpt_get_first_deform_matrices(
        mods, is_sculpt_mode, multires, positions, deformmats, deformcos,
    );
    if totleft != 0 {
        if deformcos.is_empty() {
            *deformcos = positions.to_vec();
            *deformmats = vec![MAT3_IDENTITY; positions.len()];
        }
        let orig_verts = deformcos.clone();
        let mut deformed = false;
        for md in mods.iter_mut() {
            if !md.enabled_realtime { continue; }
            if supports_deform(md) {
                // Skip leading modifiers already handled via deform matrices.
                if md.deform_matrices.is_some() && !deformed { continue; }
                if let Some(f) = md.deform_verts.as_mut() {
                    f(deformcos);
                }
                deformed = true;
            }
        }
        let mut quats = vec![QUAT_IDENTITY; positions.len()];
        bke_crazyspace_set_quats_mesh(positions, &orig_verts, deformcos, faces, &mut quats);
        for i in 0..positions.len().min(deformmats.len()) {
            let qmat = quat_to_mat3(quats[i]);
            deformmats[i] = mat3_mul(&qmat, &deformmats[i]);
        }
    }
    if deformmats.is_empty() {
        *deformcos = positions.to_vec();
        *deformmats = vec![MAT3_IDENTITY; positions.len()];
    }
}

/* ---------------- Crazyspace API (object runtime) ---------------- */

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CrazyObjectType {
    Mesh,
    Other,
}

/// Reduced `Object` + runtime crazy-space fields.
#[derive(Clone, Debug, Default)]
pub struct CrazyObject {
    pub object_type: Option<CrazyObjectType>,
    pub positions: Vec<Vec3>,
    pub crazyspace_deform_imats: Vec<Mat3>,
    pub crazyspace_deform_cos: Vec<Vec3>,
}

/// `BKE_crazyspace_api_eval`. `build` stands for
/// BKE_crazyspace_build_sculpt over the evaluated object; returns a report
/// message on error (upstream `BKE_report(RPT_ERROR, ...)`).
pub fn bke_crazyspace_api_eval(
    object: &mut CrazyObject,
    build: &mut dyn FnMut(&mut Vec<Mat3>, &mut Vec<Vec3>),
) -> Option<String> {
    if !object.crazyspace_deform_imats.is_empty() || !object.crazyspace_deform_cos.is_empty() {
        return None;
    }
    if object.object_type != Some(CrazyObjectType::Mesh) {
        return Some(
            "Crazyspace transformation is only available for Mesh type of objects".to_string(),
        );
    }
    build(&mut object.crazyspace_deform_imats, &mut object.crazyspace_deform_cos);
    None
}

fn check_vert(object: &CrazyObject, vert: i32) -> Result<usize, String> {
    if vert < 0 || vert as usize >= object.crazyspace_deform_imats.len() {
        return Err(format!(
            "Invalid vertex index {} (expected to be within 0 to {} range)",
            vert,
            object.crazyspace_deform_imats.len()
        ));
    }
    Ok(vert as usize)
}
/// `BKE_crazyspace_api_displacement_to_deformed`.
pub fn bke_crazyspace_api_displacement_to_deformed(
    object: &CrazyObject,
    vert: i32,
    displacement: Vec3,
) -> Result<Vec3, String> {
    let i = check_vert(object, vert)?;
    Ok(mat3_mul_vec(&object.crazyspace_deform_imats[i], displacement))
}
/// `BKE_crazyspace_api_displacement_to_original` (singular matrix passes
/// the displacement through unchanged).
pub fn bke_crazyspace_api_displacement_to_original(
    object: &CrazyObject,
    vert: i32,
    displacement_deformed: Vec3,
) -> Result<Vec3, String> {
    let i = check_vert(object, vert)?;
    match mat3_invert(&object.crazyspace_deform_imats[i]) {
        Some(mat) => Ok(mat3_mul_vec(&mat, displacement_deformed)),
        None => Ok(displacement_deformed),
    }
}
/// `BKE_crazyspace_api_eval_clear`.
pub fn bke_crazyspace_api_eval_clear(object: &mut CrazyObject) {
    object.crazyspace_deform_imats.clear();
    object.crazyspace_deform_cos.clear();
}

/* ------------- Curves / grease-pencil deformation ------------- */

/// `bke::crazyspace::GeometryDeformation` (owned spans).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GeometryDeformation {
    pub positions: Vec<Vec3>,
    pub deform_mats: Vec<Mat3>,
    pub handle_positions_left: Vec<Vec3>,
    pub handle_positions_right: Vec<Vec3>,
}
impl GeometryDeformation {
    pub fn translation_from_deformed_to_original(&self, position_i: usize, t: Vec3) -> Vec3 {
        if self.deform_mats.is_empty() {
            return t;
        }
        match mat3_invert(&self.deform_mats[position_i]) {
            Some(inv) => mat3_mul_vec(&inv, t),
            None => t,
        }
    }
}

/// Original curves geometry (positions + optional handles).
#[derive(Clone, Debug, Default)]
pub struct CurvesGeometryData {
    pub positions: Vec<Vec3>,
    pub handle_positions_left: Option<Vec<Vec3>>,
    pub handle_positions_right: Option<Vec<Vec3>>,
}
/// `CurvesEditHints` reduced: identity is `matches_original`.
#[derive(Clone, Debug, Default)]
pub struct CurvesEditHints {
    pub matches_original: bool,
    pub positions: Option<Vec<Vec3>>,
    pub deform_mats: Option<Vec<Mat3>>,
}

/// `get_evaluated_curves_deformation` selection logic: edit hints win;
/// otherwise evaluated positions when point counts match; otherwise the
/// original (undeformed) data.
pub fn get_evaluated_curves_deformation(
    orig: &CurvesGeometryData,
    has_eval_object: bool,
    edit_hints: Option<&CurvesEditHints>,
    eval_geometry: Option<&CurvesGeometryData>,
) -> GeometryDeformation {
    let points_num = orig.positions.len();
    let mut deformation = GeometryDeformation {
        positions: orig.positions.clone(),
        deform_mats: Vec::new(),
        handle_positions_left: orig.handle_positions_left.clone().unwrap_or_default(),
        handle_positions_right: orig.handle_positions_right.clone().unwrap_or_default(),
    };
    if !has_eval_object {
        return deformation;
    }
    let mut uses_extra_positions = false;
    if let Some(hints) = edit_hints {
        if hints.matches_original {
            if let Some(positions) = &hints.positions {
                debug_assert_eq!(positions.len(), points_num);
                deformation.positions = positions.clone();
                uses_extra_positions = true;
            }
            if let Some(mats) = &hints.deform_mats {
                debug_assert_eq!(mats.len(), points_num);
                deformation.deform_mats = mats.clone();
            }
        }
    }
    if !uses_extra_positions {
        if let Some(eval) = eval_geometry {
            if eval.positions.len() == points_num {
                deformation.positions = eval.positions.clone();
                deformation.handle_positions_left =
                    eval.handle_positions_left.clone().unwrap_or_default();
                deformation.handle_positions_right =
                    eval.handle_positions_right.clone().unwrap_or_default();
            }
        }
    }
    deformation
}

/// One grease-pencil drawing edit hint; identity via `drawing_id`.
#[derive(Clone, Debug, Default)]
pub struct DrawingEditHint {
    pub drawing_id: u64,
    pub positions: Option<Vec<Vec3>>,
    pub handle_positions_left: Option<Vec<Vec3>>,
    pub handle_positions_right: Option<Vec<Vec3>>,
    pub deform_mats: Option<Vec<Mat3>>,
}
/// Evaluated layer candidate for the fallback path.
#[derive(Clone, Debug)]
pub struct EvalDrawingCandidate {
    /// `orig_layer_index` in range and drawing-at-frame is the original.
    pub matches_original_drawing: bool,
    pub geometry: CurvesGeometryData,
}

/// `get_evaluated_grease_pencil_drawing_deformation` selection logic.
pub fn get_evaluated_grease_pencil_drawing_deformation(
    drawing_id: u64,
    orig: &CurvesGeometryData,
    has_eval_object: bool,
    drawing_hints: Option<&[DrawingEditHint]>,
    eval_candidates: &[EvalDrawingCandidate],
) -> GeometryDeformation {
    let mut deformation = GeometryDeformation {
        positions: orig.positions.clone(),
        deform_mats: Vec::new(),
        handle_positions_left: orig.handle_positions_left.clone().unwrap_or_default(),
        handle_positions_right: orig.handle_positions_right.clone().unwrap_or_default(),
    };
    if !has_eval_object {
        return deformation;
    }
    if let Some(hints) = drawing_hints {
        // get_drawing_edit_hint_for_original_drawing: first identity match.
        if let Some(hint) = hints.iter().find(|h| h.drawing_id == drawing_id) {
            if let Some(p) = &hint.positions { deformation.positions = p.clone(); }
            if let Some(p) = &hint.handle_positions_left {
                deformation.handle_positions_left = p.clone();
            }
            if let Some(p) = &hint.handle_positions_right {
                deformation.handle_positions_right = p.clone();
            }
            if let Some(m) = &hint.deform_mats { deformation.deform_mats = m.clone(); }
            return deformation;
        }
    }
    for cand in eval_candidates {
        if !cand.matches_original_drawing {
            continue;
        }
        if cand.geometry.positions.len() == orig.positions.len() {
            deformation.positions = cand.geometry.positions.clone();
            deformation.handle_positions_left =
                cand.geometry.handle_positions_left.clone().unwrap_or_default();
            deformation.handle_positions_right =
                cand.geometry.handle_positions_right.clone().unwrap_or_default();
        }
        break;
    }
    deformation
}

#[cfg(test)]
mod tests {
    use super::*;
    fn approx(a: Vec3, b: Vec3) -> bool {
        (0..3).all(|i| (a[i] - b[i]).abs() < 1e-5)
    }
    #[test]
    fn identity_deformation_gives_identity_quats() {
        let pos = vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
        let faces = vec![vec![0, 1, 2]];
        let mut quats = vec![[0.0; 4]; 3];
        bke_crazyspace_set_quats_mesh(&pos, &[], &pos, &faces, &mut quats);
        for q in quats {
            assert!(q[0].abs() > 0.999, "expected identity-ish quat, got {q:?}");
        }
    }
    #[test]
    fn rotated_deformation_rotates_displacement() {
        // Deformed triangle = original rotated 90 degrees about Z.
        let pos = vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
        let mapped = vec![[0.0, 0.0, 0.0], [0.0, 1.0, 0.0], [-1.0, 0.0, 0.0]];
        let faces = vec![vec![0, 1, 2]];
        let mut quats = vec![QUAT_IDENTITY; 3];
        bke_crazyspace_set_quats_mesh(&pos, &[], &mapped, &faces, &mut quats);
        let m = quat_to_mat3(quats[0]);
        assert!(approx(mat3_mul_vec(&m, [1.0, 0.0, 0.0]), [0.0, 1.0, 0.0]));
    }
    #[test]
    fn subsurf_toggle_and_mapped_verts() {
        let mut mods = vec![
            CrazyModifier::new(ModifierKind::Subsurf),
            CrazyModifier::new(ModifierKind::OnlyDeform),
            CrazyModifier::new(ModifierKind::Subsurf),
        ];
        let mut reeval = 0;
        let mut tagged = 0;
        let coords = bke_crazyspace_get_mapped_editverts(
            &mut mods, 1,
            &mut || reeval += 1,
            &|| vec![[1.0, 2.0, 3.0]],
            &mut || tagged += 1,
        );
        assert_eq!(coords, vec![[1.0, 2.0, 3.0]]);
        assert_eq!((reeval, tagged), (1, 1));
        assert_eq!(mods[0].mode, 0, "flag restored");
        assert_eq!(mods[2].mode, 0, "past cage index untouched");
    }
    #[test]
    fn sculpt_build_identity_without_modifiers() {
        let pos = vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
        let faces = vec![vec![0, 1, 2]];
        let (mut mats, mut cos) = (Vec::new(), Vec::new());
        bke_crazyspace_build_sculpt(
            &mut [], false, MultiresState::default(), &pos, &faces, &mut mats, &mut cos,
        );
        assert_eq!(mats, vec![MAT3_IDENTITY; 3]);
        assert_eq!(cos, pos);
    }
    #[test]
    fn api_displacement_roundtrip_and_errors() {
        let mut ob = CrazyObject {
            object_type: Some(CrazyObjectType::Mesh),
            positions: vec![[0.0; 3]],
            ..Default::default()
        };
        let err = bke_crazyspace_api_eval(&mut ob, &mut |mats, cos| {
            mats.push([[2.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]);
            cos.push([0.0; 3]);
        });
        assert!(err.is_none());
        assert_eq!(
            bke_crazyspace_api_displacement_to_deformed(&ob, 0, [1.0, 0.0, 0.0]).unwrap(),
            [2.0, 0.0, 0.0]
        );
        assert_eq!(
            bke_crazyspace_api_displacement_to_original(&ob, 0, [2.0, 0.0, 0.0]).unwrap(),
            [1.0, 0.0, 0.0]
        );
        assert!(bke_crazyspace_api_displacement_to_deformed(&ob, 5, [0.0; 3]).is_err());
        bke_crazyspace_api_eval_clear(&mut ob);
        assert!(ob.crazyspace_deform_imats.is_empty());
    }
    #[test]
    fn curves_deformation_prefers_hints() {
        let orig = CurvesGeometryData { positions: vec![[0.0; 3]], ..Default::default() };
        let hints = CurvesEditHints {
            matches_original: true,
            positions: Some(vec![[9.0, 0.0, 0.0]]),
            deform_mats: None,
        };
        let eval = CurvesGeometryData { positions: vec![[5.0, 0.0, 0.0]], ..Default::default() };
        let d = get_evaluated_curves_deformation(&orig, true, Some(&hints), Some(&eval));
        assert_eq!(d.positions, vec![[9.0, 0.0, 0.0]]);
        let d2 = get_evaluated_curves_deformation(&orig, false, Some(&hints), Some(&eval));
        assert_eq!(d2.positions, vec![[0.0; 3]]);
    }
}

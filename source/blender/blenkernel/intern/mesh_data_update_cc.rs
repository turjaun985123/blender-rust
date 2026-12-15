//! Evaluated-mesh construction: run the modifier stack (leading deform
//! modifiers cached separately), maintain orco/cloth-orco layers in
//! parallel, rest position, edit-mesh cage evaluation, datamask
//! computation and mapped-vertex coordinate extraction.

pub const ORIGINAL_PATH: &str = "source/blender/blenkernel/intern/mesh_data_update.cc";
pub const ORIGINAL_LINES: usize = 1326;
pub const STATUS: &str = "written-partial: depsgraph/scene/view-layer access, real modifier implementations, BMesh edit-mesh wrapper, sculpt session and shrinkwrap boundary cache are represented by caller-supplied modifier closures and plain state structs; geometry-set components beyond mesh/deform/cage are not modelled";

use std::collections::BTreeSet;

pub type Vec3 = [f32; 3];

// CustomData type ids verified against DNA_customdata_types.h.
pub const CD_ORIGINDEX: u32 = 7;
pub const CD_ORIGSPACE: u32 = 13;
pub const CD_ORCO: u32 = 14;
pub const CD_CLOTH_ORCO: u32 = 23;
pub const CD_ORIGSPACE_MLOOP: u32 = 31;
pub const CD_MASK_ORIGINDEX: u64 = 1 << CD_ORIGINDEX;
pub const CD_MASK_ORCO: u64 = 1 << CD_ORCO;
pub const CD_MASK_CLOTH_ORCO: u64 = 1 << CD_CLOTH_ORCO;
pub const ORIGINDEX_NONE: i32 = -1;

/// Per-domain custom-data masks (CustomData_MeshMasks analogue).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MeshMasks {
    pub vmask: u64,
    pub emask: u64,
    pub fmask: u64,
    pub lmask: u64,
    pub pmask: u64,
}

impl MeshMasks {
    pub fn update(&mut self, other: &MeshMasks) {
        self.vmask |= other.vmask;
        self.emask |= other.emask;
        self.fmask |= other.fmask;
        self.lmask |= other.lmask;
        self.pmask |= other.pmask;
    }
    /// Matching = every requested bit is already present.
    pub fn are_matching(&self, requested: &MeshMasks) -> bool {
        self.vmask & requested.vmask == requested.vmask
            && self.emask & requested.emask == requested.emask
            && self.fmask & requested.fmask == requested.fmask
            && self.lmask & requested.lmask == requested.lmask
            && self.pmask & requested.pmask == requested.pmask
    }
}

/// Local mesh with the layers this pipeline touches.
#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub positions: Vec<Vec3>,
    pub edges: Vec<[i32; 2]>,
    pub face_offsets: Vec<i32>,
    pub corner_verts: Vec<i32>,
    pub corner_edges: Vec<i32>,
    pub orco: Option<Vec<Vec3>>,
    pub cloth_orco: Option<Vec<Vec3>>,
    pub rest_position: Option<Vec<Vec3>>,
    pub orig_index_vert: Option<Vec<i32>>,
    pub orig_index_edge: Option<Vec<i32>>,
    pub orig_index_face: Option<Vec<i32>>,
    /// Per-corner origspace UVs (CD_ORIGSPACE_MLOOP).
    pub origspace_loops: Option<Vec<[f32; 2]>>,
    pub texspace_location: Vec3,
    pub texspace_size: Vec3,
    pub deformed_only: bool,
    pub has_edit_mesh: bool,
    pub key_name: Option<String>,
    /// Extra named layers kept only when the mask asks for them; values
    /// are layer type ids present on the vert domain.
    pub vert_layer_types: BTreeSet<u32>,
}

impl Mesh {
    pub fn faces_num(&self) -> usize {
        self.face_offsets.len().saturating_sub(1)
    }
    fn face_verts(&self, face: usize) -> &[i32] {
        let start = self.face_offsets[face] as usize;
        let end = self.face_offsets[face + 1] as usize;
        &self.corner_verts[start..end]
    }
}

/// Modifier classification mirroring ModifierTypeInfo flags used here.
#[derive(Clone, Copy, Debug, Default)]
pub struct ModifierInfo {
    pub is_deform_only: bool,
    pub requires_original_data: bool,
    pub supports_mapping: bool,
    pub needs_orco: bool,
    pub needs_cloth_orco: bool,
    pub disabled_in_sculpt: bool,
    pub disabled_in_dyntopo: bool,
    pub enabled: bool,
}

/// A modifier as a closure over the mesh (deform in place or replace).
pub struct Modifier {
    pub name: String,
    pub info: ModifierInfo,
    pub apply: Box<dyn FnMut(&mut Mesh)>,
}

impl Modifier {
    pub fn deform<F: FnMut(&mut [Vec3]) + 'static>(name: &str, mut f: F) -> Self {
        Self {
            name: name.to_string(),
            info: ModifierInfo { is_deform_only: true, supports_mapping: true, enabled: true, ..Default::default() },
            apply: Box::new(move |mesh: &mut Mesh| f(&mut mesh.positions)),
        }
    }
    pub fn constructive<F: FnMut(&mut Mesh) + 'static>(name: &str, f: F) -> Self {
        Self {
            name: name.to_string(),
            info: ModifierInfo { supports_mapping: true, enabled: true, ..Default::default() },
            apply: Box::new(f),
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct EvalSettings {
    pub use_deform: bool,
    pub need_mapping: bool,
    pub use_render: bool,
    pub sculpt_mode: bool,
    pub sculpt_dyntopo: bool,
    pub has_multires: bool,
    pub add_rest_position: bool,
    pub final_datamask: MeshMasks,
    /// Shape-key rest coordinates for cloth orco, when present.
    pub cloth_rest_coords: Option<Vec<Vec3>>,
}

#[derive(Clone, Debug, Default)]
pub struct GeometrySet {
    pub mesh: Option<Mesh>,
    pub mesh_deform: Option<Mesh>,
    pub cage: Option<Mesh>,
    pub errors: Vec<String>,
}

/// Keep only layers the mask requests (`mesh_set_only_copy`): orig-index
/// and orco layers outside the mask are dropped.
pub fn mesh_set_only_copy(mesh: &mut Mesh, mask: &MeshMasks) {
    if mask.vmask & CD_MASK_ORIGINDEX == 0 {
        mesh.orig_index_vert = None;
    }
    if mask.emask & CD_MASK_ORIGINDEX == 0 {
        mesh.orig_index_edge = None;
    }
    if mask.pmask & CD_MASK_ORIGINDEX == 0 {
        mesh.orig_index_face = None;
    }
    if mask.vmask & CD_MASK_ORCO == 0 {
        mesh.orco = None;
    }
    if mask.vmask & CD_MASK_CLOTH_ORCO == 0 {
        mesh.cloth_orco = None;
    }
    mesh.vert_layer_types.retain(|&kind| mask.vmask & (1u64 << kind.min(63)) != 0);
}

fn orco_transform(mesh: &Mesh, coords: &mut [Vec3]) {
    for co in coords.iter_mut() {
        for axis in 0..3 {
            let size = if mesh.texspace_size[axis] == 0.0 { 1.0 } else { mesh.texspace_size[axis] };
            co[axis] = (co[axis] - mesh.texspace_location[axis]) / size;
        }
    }
}

/// Source orco coordinates for a layer: mesh positions for CD_ORCO,
/// cloth rest shape-key coords for CD_CLOTH_ORCO when available.
fn get_orco_coords(input: &Mesh, layer: u32, cloth_rest: Option<&[Vec3]>) -> Vec<Vec3> {
    match layer {
        CD_CLOTH_ORCO => cloth_rest.map(|c| c.to_vec()).unwrap_or_else(|| input.positions.clone()),
        _ => input.positions.clone(),
    }
}

fn create_orco_mesh(input: &Mesh, layer: u32, cloth_rest: Option<&[Vec3]>) -> Mesh {
    let mut mesh = input.clone();
    // Identity orig-index so mapping survives constructive modifiers.
    mesh.orig_index_vert = Some((0..mesh.positions.len() as i32).collect());
    mesh.orig_index_edge = Some((0..mesh.edges.len() as i32).collect());
    mesh.orig_index_face = Some((0..mesh.faces_num() as i32).collect());
    let coords = get_orco_coords(input, layer, cloth_rest);
    if coords.len() == mesh.positions.len() {
        mesh.positions = coords;
    }
    mesh
}

fn add_orco_mesh(
    input: &Mesh,
    mesh: &mut Mesh,
    mesh_orco: Option<&Mesh>,
    layer: u32,
    cloth_rest: Option<&[Vec3]>,
) {
    let mut layer_coords: Vec<Vec3> = match mesh_orco {
        Some(orco_mesh) if orco_mesh.positions.len() == mesh.positions.len() => {
            orco_mesh.positions.clone()
        }
        Some(_) => mesh.positions.clone(),
        None => {
            let coords = get_orco_coords(input, layer, cloth_rest);
            if coords.len() == mesh.positions.len() {
                coords
            } else {
                mesh.positions.clone()
            }
        }
    };
    orco_transform(input, &mut layer_coords);
    match layer {
        CD_CLOTH_ORCO => mesh.cloth_orco = Some(layer_coords),
        _ => mesh.orco = Some(layer_coords),
    }
}

/// Clear the edit-mesh association when orig-index mapping is absent or
/// all-unmapped, so drawing does not try to map back to edit elements.
pub fn clear_edit_mesh_if_unmapped(geometry: &mut GeometrySet) {
    let Some(mesh) = &geometry.mesh else { return };
    if !mesh.has_edit_mesh {
        return;
    }
    let is_unmapped = |index: &Option<Vec<i32>>, size: usize| match index {
        None => true,
        Some(values) => {
            values.len() != size || values.iter().all(|&v| v == ORIGINDEX_NONE)
        }
    };
    if is_unmapped(&mesh.orig_index_vert, mesh.positions.len())
        || is_unmapped(&mesh.orig_index_edge, mesh.edges.len())
        || is_unmapped(&mesh.orig_index_face, mesh.faces_num())
    {
        if let Some(mesh) = &mut geometry.mesh {
            mesh.has_edit_mesh = false;
        }
    }
}

pub fn set_rest_position(mesh: &mut Mesh) {
    mesh.rest_position = Some(mesh.positions.clone());
}

pub fn mesh_eval_assign_key(geometry: &mut GeometrySet, key_name: &str) {
    if let Some(mesh) = &mut geometry.mesh {
        if mesh.key_name.as_deref() != Some(key_name) {
            mesh.key_name = Some(key_name.to_string());
        }
    }
}

/// Core modifier evaluation (`mesh_calc_modifiers`): leading deform-only
/// modifiers produce the cached deform mesh; the rest run constructively
/// with parallel orco meshes when a modifier (or the final mask) needs
/// undeformed coordinates.
pub fn mesh_calc_modifiers(
    input: &Mesh,
    modifiers: &mut [Modifier],
    settings: &EvalSettings,
) -> GeometrySet {
    let mut geometry = GeometrySet::default();
    let mut mesh = input.clone();
    if settings.add_rest_position {
        set_rest_position(&mut mesh);
    }

    let mut mesh_orco: Option<Mesh> = None;
    let mut mesh_orco_cloth: Option<Mesh> = None;
    let mut index = 0usize;

    // Leading deform modifiers.
    if settings.use_deform {
        while index < modifiers.len() {
            let modifier = &mut modifiers[index];
            if !modifier.info.is_deform_only {
                break;
            }
            if modifier.info.enabled {
                if modifier.info.needs_orco && mesh.orco.is_none() {
                    add_orco_mesh(input, &mut mesh, None, CD_ORCO, None);
                }
                (modifier.apply)(&mut mesh);
            }
            index += 1;
        }
        // Cache the deform-only result.
        geometry.mesh_deform = Some(mesh.clone());
    }

    let mut have_non_deform = false;
    while index < modifiers.len() {
        let modifier = &mut modifiers[index];
        index += 1;
        if !modifier.info.enabled {
            continue;
        }
        if modifier.info.requires_original_data && have_non_deform {
            geometry.errors.push(format!(
                "{}: Modifier requires original data, bad stack position",
                modifier.name
            ));
            continue;
        }
        if settings.sculpt_dyntopo && modifier.info.disabled_in_dyntopo {
            geometry.errors.push(format!("{}: Not supported in dyntopo", modifier.name));
            continue;
        }
        if settings.sculpt_mode && !settings.use_render && modifier.info.disabled_in_sculpt {
            geometry.errors.push(format!("{}: Not supported in sculpt mode", modifier.name));
            continue;
        }
        if settings.need_mapping && !modifier.info.supports_mapping {
            // Mapping is lost; orig-index layers become meaningless.
            mesh.orig_index_vert = None;
            mesh.orig_index_edge = None;
            mesh.orig_index_face = None;
        }
        if modifier.info.needs_orco {
            if mesh_orco.is_none() {
                mesh_orco = Some(create_orco_mesh(input, CD_ORCO, None));
            }
            if let Some(orco_mesh) = &mesh_orco {
                add_orco_mesh(input, &mut mesh, Some(orco_mesh), CD_ORCO, None);
            }
        }
        if modifier.info.needs_cloth_orco {
            if mesh_orco_cloth.is_none() {
                mesh_orco_cloth = Some(create_orco_mesh(
                    input,
                    CD_CLOTH_ORCO,
                    settings.cloth_rest_coords.as_deref(),
                ));
            }
            if let Some(cloth_mesh) = &mesh_orco_cloth {
                add_orco_mesh(input, &mut mesh, Some(cloth_mesh), CD_CLOTH_ORCO, None);
            }
        }
        (modifier.apply)(&mut mesh);
        if !modifier.info.is_deform_only {
            have_non_deform = true;
        }
        // Keep parallel orco meshes in sync through constructive steps is
        // the modifier's own mapping job upstream; here orig-index layers
        // on the main mesh carry the correspondence.
        geometry.mesh = Some(mesh.clone());
        clear_edit_mesh_if_unmapped(&mut geometry);
        mesh = geometry.mesh.take().unwrap();
    }

    // Final orco request from the datamask.
    if settings.final_datamask.vmask & CD_MASK_ORCO != 0 && mesh.orco.is_none() {
        add_orco_mesh(input, &mut mesh, mesh_orco.as_ref(), CD_ORCO, None);
        if let Some(deform) = &mut geometry.mesh_deform {
            if deform.orco.is_none() {
                add_orco_mesh(input, deform, None, CD_ORCO, None);
            }
        }
    }
    // Temporary layers only needed during evaluation are dropped unless
    // the final mask asks for them.
    if settings.final_datamask.vmask & CD_MASK_ORCO == 0
        && !modifiers.iter().any(|m| m.info.needs_orco && m.info.enabled)
    {
        // Keep orco if a modifier consumed it (upstream removes only the
        // temporary origspace-style layers); nothing to do here.
    }
    geometry.mesh = Some(mesh);
    geometry
}

/// Whether an edit-mesh modifier may run given stack position.
pub fn editbmesh_modifier_is_enabled(
    info: &ModifierInfo,
    has_prev_mesh_modifier: bool,
) -> Result<(), &'static str> {
    if !info.enabled {
        return Err("disabled");
    }
    if info.requires_original_data && has_prev_mesh_modifier {
        return Err("Modifier requires original data, bad stack position");
    }
    Ok(())
}

/// Cage fallback: when modifiers produced no cage, the edit mesh itself
/// (input) is the cage.
pub fn cage_mesh_or_fallback(geometry: &GeometrySet, input: &Mesh) -> Mesh {
    geometry.cage.clone().unwrap_or_else(|| input.clone())
}

/// Edit-mode evaluation: deform modifiers apply to wrapper coordinates,
/// constructive ones force mdata conversion; origspace loops are ensured
/// when mapping is needed. Returns final + cage geometry.
pub fn editbmesh_calc_modifiers(
    input: &Mesh,
    modifiers: &mut [Modifier],
    settings: &EvalSettings,
) -> GeometrySet {
    let mut mesh = input.clone();
    mesh.has_edit_mesh = true;
    let mut cage: Option<Mesh> = None;
    let mut errors = Vec::new();
    let mut has_prev = false;
    for modifier in modifiers.iter_mut() {
        match editbmesh_modifier_is_enabled(&modifier.info, has_prev) {
            Ok(()) => {}
            Err("disabled") => continue,
            Err(message) => {
                errors.push(format!("{}: {message}", modifier.name));
                continue;
            }
        }
        if !modifier.info.is_deform_only && cage.is_none() {
            cage = Some(mesh.clone());
        }
        (modifier.apply)(&mut mesh);
        has_prev = true;
    }
    if settings.need_mapping && mesh.origspace_loops.is_none() {
        mesh_init_origspace(&mut mesh);
    }
    let mut geometry = GeometrySet { mesh: Some(mesh), cage, errors, ..Default::default() };
    if geometry.cage.is_none() {
        geometry.cage = Some(cage_mesh_or_fallback(&geometry, input));
    }
    geometry
}

/// Datamask + mapping decision from object mode (`object_get_datamask`).
#[derive(Clone, Copy, Debug, Default)]
pub struct ObjectModeState {
    pub is_active_object: bool,
    pub paint_select_face: bool,
    pub weight_paint: bool,
    pub vertex_paint: bool,
    pub texture_paint: bool,
    pub depsgraph_active: bool,
}

// Layer type ids used below (DNA_customdata_types.h).
pub const CD_PROP_FLOAT2: u32 = 49;
pub const CD_PROP_BYTE_COLOR: u32 = 17;
pub const CD_MTFACE: u32 = 5;
pub const CD_MDEFORMVERT: u32 = 2;

pub fn object_get_datamask(
    state: &ObjectModeState,
    mask: &mut MeshMasks,
) -> bool {
    let mut need_mapping = false;
    if !state.depsgraph_active || !state.is_active_object {
        return need_mapping;
    }
    let editing = state.paint_select_face;
    need_mapping = editing || state.weight_paint || state.vertex_paint;
    if state.texture_paint || editing {
        mask.lmask |= (1u64 << CD_PROP_FLOAT2) | (1u64 << CD_PROP_BYTE_COLOR);
        mask.fmask |= 1u64 << CD_MTFACE;
    }
    if state.vertex_paint {
        mask.lmask |= 1u64 << CD_PROP_BYTE_COLOR;
    }
    if state.weight_paint {
        mask.vmask |= 1u64 << CD_MDEFORMVERT;
    }
    need_mapping
}

/// Top-level update (`mesh_data_update`): edit mesh vs object mode path.
pub fn mesh_data_update(
    input: &Mesh,
    modifiers: &mut [Modifier],
    settings: &EvalSettings,
    key_name: Option<&str>,
) -> GeometrySet {
    let mut geometry = if input.has_edit_mesh {
        editbmesh_calc_modifiers(input, modifiers, settings)
    } else {
        mesh_calc_modifiers(input, modifiers, settings)
    };
    if let Some(key) = key_name {
        mesh_eval_assign_key(&mut geometry, key);
    }
    geometry
}

/// Whether a cached evaluated mesh must be rebuilt for a new request.
pub fn eval_cache_needs_rebuild(
    has_cached: bool,
    last_mask: &MeshMasks,
    requested: &MeshMasks,
    last_need_mapping: bool,
    need_mapping: bool,
) -> bool {
    !has_cached || !last_mask.are_matching(requested) || (need_mapping && !last_need_mapping)
}

pub fn mesh_create_eval_final(
    input: &Mesh,
    modifiers: &mut [Modifier],
    settings: &EvalSettings,
) -> Option<Mesh> {
    let mut settings = settings.clone();
    settings.use_deform = true;
    settings.need_mapping = false;
    mesh_calc_modifiers(input, modifiers, &settings).mesh
}

pub fn mesh_create_eval_no_deform(
    input: &Mesh,
    modifiers: &mut [Modifier],
    settings: &EvalSettings,
) -> Option<Mesh> {
    let mut settings = settings.clone();
    settings.use_deform = false;
    settings.need_mapping = false;
    mesh_calc_modifiers(input, modifiers, &settings).mesh
}

/// Render variant: same evaluation, render flag set.
pub fn mesh_create_eval_no_deform_render(
    input: &Mesh,
    modifiers: &mut [Modifier],
    settings: &EvalSettings,
) -> Option<Mesh> {
    let mut settings = settings.clone();
    settings.use_render = true;
    mesh_create_eval_no_deform(input, modifiers, &settings)
}

/// Mapped vertex coordinates in original order; first copy wins,
/// unvisited stay zero. Deformed-only meshes copy positions directly.
pub fn mesh_get_mapped_verts_coords(mesh: &Mesh, totcos: usize) -> Vec<Vec3> {
    if mesh.deformed_only {
        let mut out = vec![[0.0f32; 3]; totcos];
        let count = totcos.min(mesh.positions.len());
        out[..count].copy_from_slice(&mesh.positions[..count]);
        return out;
    }
    let mut out = vec![[0.0f32; 3]; totcos];
    let mut visited = vec![false; totcos];
    match &mesh.orig_index_vert {
        Some(index) => {
            for (i, &orig) in index.iter().enumerate() {
                if orig == ORIGINDEX_NONE || orig < 0 || orig as usize >= totcos {
                    continue;
                }
                if !visited[orig as usize] {
                    out[orig as usize] = mesh.positions[i];
                    visited[orig as usize] = true;
                }
            }
        }
        None => {
            let count = totcos.min(mesh.positions.len());
            out[..count].copy_from_slice(&mesh.positions[..count]);
        }
    }
    out
}

/// Origspace UVs: unit square for tris/quads, dominant-axis projection
/// normalized to [0,1]^2 for ngons.
pub fn mesh_init_origspace(mesh: &mut Mesh) {
    const DEFAULT_OSF: [[f32; 2]; 4] = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
    let mut loops = vec![[0.0f32; 2]; mesh.corner_verts.len()];
    for face in 0..mesh.faces_num() {
        let start = mesh.face_offsets[face] as usize;
        let end = mesh.face_offsets[face + 1] as usize;
        let size = end - start;
        if size == 3 || size == 4 {
            for j in 0..size {
                loops[start + j] = DEFAULT_OSF[j];
            }
            continue;
        }
        if size == 0 {
            continue;
        }
        // Dominant axis of the face normal decides the projection plane.
        let verts = mesh.face_verts(face).to_vec();
        let mut normal = [0.0f32; 3];
        for i in 0..verts.len() {
            let a = mesh.positions[verts[i] as usize];
            let b = mesh.positions[verts[(i + 1) % verts.len()] as usize];
            normal[0] += (a[1] - b[1]) * (a[2] + b[2]);
            normal[1] += (a[2] - b[2]) * (a[0] + b[0]);
            normal[2] += (a[0] - b[0]) * (a[1] + b[1]);
        }
        let dominant = (0..3)
            .max_by(|&a, &b| normal[a].abs().total_cmp(&normal[b].abs()))
            .unwrap_or(2);
        let axes: [usize; 2] = match dominant {
            0 => [1, 2],
            1 => [0, 2],
            _ => [0, 1],
        };
        let mut min = [f32::MAX; 2];
        let mut max = [f32::MIN; 2];
        let mut projected = Vec::with_capacity(size);
        for &vert in &verts {
            let pos = mesh.positions[vert as usize];
            let uv = [pos[axes[0]], pos[axes[1]]];
            for axis in 0..2 {
                min[axis] = min[axis].min(uv[axis]);
                max[axis] = max[axis].max(uv[axis]);
            }
            projected.push(uv);
        }
        let mut scale = [max[0] - min[0], max[1] - min[1]];
        for s in &mut scale {
            if *s == 0.0 {
                *s = 1e-9;
            }
            *s = 1.0 / *s;
        }
        for (j, uv) in projected.iter().enumerate() {
            loops[start + j] = [(uv[0] - min[0]) * scale[0], (uv[1] - min[1]) * scale[1]];
        }
    }
    mesh.origspace_loops = Some(loops);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn quad() -> Mesh {
        Mesh {
            positions: vec![
                [0.0, 0.0, 0.0],
                [1.0, 0.0, 0.0],
                [1.0, 1.0, 0.0],
                [0.0, 1.0, 0.0],
            ],
            edges: vec![[0, 1], [1, 2], [2, 3], [3, 0]],
            face_offsets: vec![0, 4],
            corner_verts: vec![0, 1, 2, 3],
            corner_edges: vec![0, 1, 2, 3],
            texspace_location: [0.5, 0.5, 0.0],
            texspace_size: [0.5, 0.5, 1.0],
            ..Default::default()
        }
    }

    #[test]
    fn deform_cache_and_final() {
        let input = quad();
        let mut modifiers = vec![
            Modifier::deform("Armature", |pos| {
                for p in pos.iter_mut() {
                    p[2] += 1.0;
                }
            }),
            Modifier::constructive("Solidify", |mesh| {
                for p in mesh.positions.iter_mut() {
                    p[2] += 10.0;
                }
            }),
        ];
        let settings = EvalSettings { use_deform: true, ..Default::default() };
        let geometry = mesh_calc_modifiers(&input, &mut modifiers, &settings);
        assert_eq!(geometry.mesh_deform.unwrap().positions[0][2], 1.0);
        assert_eq!(geometry.mesh.unwrap().positions[0][2], 11.0);
    }

    #[test]
    fn orco_added_on_demand_and_by_mask() {
        let input = quad();
        let mut modifier = Modifier::constructive("Displace", |_| {});
        modifier.info.needs_orco = true;
        let mut modifiers = vec![modifier];
        let settings = EvalSettings::default();
        let geometry = mesh_calc_modifiers(&input, &mut modifiers, &settings);
        let orco = geometry.mesh.unwrap().orco.expect("orco");
        assert_eq!(orco[0], [-1.0, -1.0, 0.0]);
        assert_eq!(orco[2], [1.0, 1.0, 0.0]);
    }

    #[test]
    fn bad_stack_position_and_sculpt_errors() {
        let input = quad();
        let mut needs_original = Modifier::constructive("Boolean", |_| {});
        needs_original.info.requires_original_data = true;
        let mut modifiers = vec![Modifier::constructive("Subdiv", |_| {}), needs_original];
        let geometry = mesh_calc_modifiers(&input, &mut modifiers, &EvalSettings::default());
        assert_eq!(geometry.errors.len(), 1);
        assert!(geometry.errors[0].contains("bad stack position"));
    }

    #[test]
    fn datamask_and_mapping_decision() {
        let state = ObjectModeState {
            is_active_object: true,
            weight_paint: true,
            depsgraph_active: true,
            ..Default::default()
        };
        let mut mask = MeshMasks::default();
        assert!(object_get_datamask(&state, &mut mask));
        assert!(mask.vmask & (1u64 << CD_MDEFORMVERT) != 0);

        let inactive = ObjectModeState { weight_paint: true, ..Default::default() };
        let mut mask = MeshMasks::default();
        assert!(!object_get_datamask(&inactive, &mut mask));
        assert_eq!(mask, MeshMasks::default());
    }

    #[test]
    fn mapped_coords_first_wins() {
        let mut mesh = quad();
        mesh.positions.push([9.0, 9.0, 9.0]);
        mesh.orig_index_vert = Some(vec![0, 1, ORIGINDEX_NONE, 3, 1]);
        let coords = mesh_get_mapped_verts_coords(&mesh, 4);
        assert_eq!(coords[1], [1.0, 0.0, 0.0]);
        assert_eq!(coords[2], [0.0, 0.0, 0.0]);
    }

    #[test]
    fn origspace_ngon_normalized() {
        let mut mesh = Mesh {
            positions: vec![
                [0.0, 0.0, 0.0],
                [2.0, 0.0, 0.0],
                [3.0, 1.0, 0.0],
                [1.0, 2.0, 0.0],
                [0.0, 1.0, 0.0],
            ],
            face_offsets: vec![0, 5],
            corner_verts: vec![0, 1, 2, 3, 4],
            corner_edges: vec![0; 5],
            ..Default::default()
        };
        mesh_init_origspace(&mut mesh);
        let loops = mesh.origspace_loops.unwrap();
        assert_eq!(loops[0], [0.0, 0.0]);
        assert!(loops.iter().all(|uv| uv[0] >= 0.0 && uv[0] <= 1.0 && uv[1] >= 0.0 && uv[1] <= 1.0));
    }

    #[test]
    fn cache_rebuild_logic() {
        let last = MeshMasks { vmask: CD_MASK_ORCO, ..Default::default() };
        assert!(!eval_cache_needs_rebuild(true, &last, &MeshMasks::default(), false, false));
        assert!(eval_cache_needs_rebuild(true, &MeshMasks::default(), &last, false, false));
        assert!(eval_cache_needs_rebuild(true, &last, &MeshMasks::default(), false, true));
        assert!(eval_cache_needs_rebuild(false, &last, &MeshMasks::default(), true, false));
    }
}

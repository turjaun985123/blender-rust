//! Rust equivalent of upstream Blender file `source/blender/io/alembic/intern/abc_reader_mesh.cc`.
//! Self-contained stand-in records; no copied upstream code. Alembic face
//! winding is clockwise (RenderMan convention), so loops are reversed on read.
pub const ORIGINAL_PATH: &str = "source/blender/io/alembic/intern/abc_reader_mesh.cc";
pub const ORIGINAL_LINES: u32 = 1366;
pub const STATUS: &str = "written-partial: Alembic IPolyMeshSchema/ISubDSchema/IFaceSet/geom-params behind AbcMeshDataProvider trait; mesh validate/edge calc/customdata/velocity/material creation behind provider hooks; all sample logic, topology, crease and subdiv mapping implemented over stand-in records";

use std::collections::HashMap;

/// DNA_material_types.h: `#define MAXMAT (32767 - 1)`.
pub const MAXMAT: usize = 32767 - 1;
/// DNA_modifier_types.h MeshSeqCacheModifierReadFlag values.
pub const MOD_MESHSEQ_READ_VERT: i32 = 1 << 0;
pub const MOD_MESHSEQ_READ_POLY: i32 = 1 << 1;
pub const MOD_MESHSEQ_READ_UV: i32 = 1 << 2;
pub const MOD_MESHSEQ_READ_COLOR: i32 = 1 << 3;
pub const MOD_MESHSEQ_INTERPOLATE_VERTICES: i32 = 1 << 4;
pub const MOD_MESHSEQ_READ_ATTRIBUTES: i32 = 1 << 5;
/// MOD_MESHSEQ_READ_ALL excludes INTERPOLATE_VERTICES.
pub const MOD_MESHSEQ_READ_ALL: i32 = MOD_MESHSEQ_READ_VERT
    | MOD_MESHSEQ_READ_POLY
    | MOD_MESHSEQ_READ_UV
    | MOD_MESHSEQ_READ_COLOR
    | MOD_MESHSEQ_READ_ATTRIBUTES;
/// DNA_object_types.h object type for meshes (stand-in tag).
pub const OB_MESH: i32 = 1;
/// DNA_modifier_types.h eSubsurfUVSmooth values.
pub const SUBSURF_UV_SMOOTH_NONE: i16 = 0;
pub const SUBSURF_UV_SMOOTH_PRESERVE_CORNERS: i16 = 1;
pub const SUBSURF_UV_SMOOTH_PRESERVE_CORNERS_AND_JUNCTIONS: i16 = 2;
pub const SUBSURF_UV_SMOOTH_PRESERVE_CORNERS_JUNCTIONS_AND_CONCAVE: i16 = 3;
pub const SUBSURF_UV_SMOOTH_PRESERVE_BOUNDARIES: i16 = 4;
pub const SUBSURF_UV_SMOOTH_ALL: i16 = 5;
/// DNA_modifier_types.h eSubsurfBoundarySmooth values.
pub const SUBSURF_BOUNDARY_SMOOTH_ALL: i16 = 0;
pub const SUBSURF_BOUNDARY_SMOOTH_PRESERVE_CORNERS: i16 = 1;
/// abc_util.h AbcFaceVaryingInterpolateBoundary values.
pub const ABC_FVAR_ALL: i32 = 0;
pub const ABC_FVAR_EDGE_AND_CORNERS: i32 = 1;
pub const ABC_FVAR_NONE: i32 = 2;
pub const ABC_FVAR_BOUNDARIES: i32 = 3;
/// abc_util.h AbcInterpolateBoundary values.
pub const ABC_BOUNDARY_NONE: i32 = 0;
pub const ABC_BOUNDARY_EDGE_AND_CORNERS: i32 = 1;
pub const ABC_BOUNDARY_EDGE_ONLY: i32 = 2;

/// Yup (Alembic) to Zup (Blender): `[x, -z, y]`.
pub fn copy_zup_from_yup(v: [f32; 3]) -> [f32; 3] {
    [v[0], -v[2], v[1]]
}
/// BKE_subdiv sharpness_to_crease: `sqrt(sharpness * 0.1)`.
pub fn sharpness_to_crease(sharpness: f32) -> f32 {
    (sharpness * 0.1).sqrt()
}
fn index_in_range(index: i64, size: usize) -> bool {
    index >= 0 && (index as usize) < size
}

#[derive(Clone, Debug, Default)]
pub struct ImportSettings {
    pub is_sequence: bool,
    pub always_add_cache_reader: bool,
    pub validate_meshes: bool,
    pub blender_archive_version_prior_44: bool,
    pub read_flag: i32,
}
#[derive(Clone, Debug, Default)]
pub struct AbcReadGeometryParams {
    pub velocity_name: String,
    pub velocity_scale: f32,
    pub read_flag: i32,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct SampleSelector {
    pub time: f64,
    pub index: i64,
}
#[derive(Clone, Copy, Debug)]
pub struct SampleInterpolationSettings {
    pub ceil_index: i64,
    pub weight: f64,
}

/// Stand-in Mesh record.
#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub name: String,
    pub vert_positions: Vec<[f32; 3]>,
    pub face_offsets: Vec<i32>,
    pub corner_verts: Vec<i32>,
    pub edges: Vec<[i32; 2]>,
    pub uv_map: Vec<[f32; 2]>,
    pub uv_map_name: String,
    pub corner_normals: Option<Vec<[f32; 3]>>,
    pub vert_normals: Option<Vec<[f32; 3]>>,
    pub material_indices: Vec<i32>,
    pub crease_vert: Vec<f32>,
    pub crease_edge: Vec<f32>,
    pub positions_changed: bool,
}
impl Mesh {
    pub fn verts_num(&self) -> usize { self.vert_positions.len() }
    pub fn faces_num(&self) -> usize { self.face_offsets.len() }
    pub fn corners_num(&self) -> usize { self.corner_verts.len() }
    pub fn face_range(&self, face: usize) -> (usize, usize) {
        let start = self.face_offsets[face] as usize;
        let end = if face + 1 < self.face_offsets.len() {
            self.face_offsets[face + 1] as usize
        } else {
            self.corner_verts.len()
        };
        (start, end)
    }
}

/// Alembic geometry scope for geom params.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GeometryScope {
    Constant,
    Uniform,
    Varying,
    Vertex,
    FaceVarying,
    Unknown,
}
/// UV scope classification from abc_customdata (stand-in).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AbcUvScope {
    None,
    Loop,
    Vertex,
}

/// Data common to IPolyMeshSchema and ISubDSchema samples (AbcMeshData).
#[derive(Clone, Debug, Default)]
pub struct AbcMeshData {
    pub iobject_full_name: String,
    pub schema_name: String,
    pub face_indices: Vec<i32>,
    pub face_counts: Vec<i32>,
    pub face_indices_num_samples: usize,
    pub face_counts_num_samples: usize,
    pub interpolation_settings: Option<SampleInterpolationSettings>,
    pub positions: Vec<[f32; 3]>,
    pub ceil_positions: Option<Vec<[f32; 3]>>,
    pub uvs: Option<Vec<[f32; 2]>>,
    pub uvs_indices: Option<Vec<u32>>,
    pub uv_scope: AbcUvScope,
    pub uv_name: String,
    pub normals: Option<Vec<[f32; 3]>>,
    pub normals_scope: GeometryScope,
    pub velocities: Option<Vec<[f32; 3]>>,
    pub has_arb_geom_params: bool,
}
impl Default for GeometryScope {
    fn default() -> Self { GeometryScope::Unknown }
}
impl Default for AbcUvScope {
    fn default() -> Self { AbcUvScope::None }
}

/// External surface: Alembic schemas, face sets, customdata, mesh kernel ops.
pub trait AbcMeshDataProvider {
    fn poly_schema_valid(&self, object_path: &str) -> bool;
    fn subd_schema_valid(&self, object_path: &str) -> bool;
    fn header_is_poly_mesh(&self, object_path: &str) -> bool;
    fn header_is_subd(&self, object_path: &str) -> bool;
    /// Child face-set names of the object (unsorted; caller sorts).
    fn face_set_names(&self, object_path: &str) -> Vec<String>;
    /// Face indices of one face set at the selector; None when invalid.
    fn face_set_faces(&self, object_path: &str, name: &str, selector: SampleSelector) -> Option<Vec<i32>>;
    fn face_set_is_constant(&self, object_path: &str, name: &str) -> bool;
    /// Extract a poly/subd sample; Err mirrors an Alembic exception.
    fn extract_poly_mesh_data(&mut self, object_path: &str, selector: SampleSelector,
                              params: &AbcReadGeometryParams, for_topology_check: bool)
        -> Result<AbcMeshData, String>;
    fn extract_subd_mesh_data(&mut self, object_path: &str, selector: SampleSelector,
                              params: &AbcReadGeometryParams, for_topology_check: bool)
        -> Result<AbcMeshData, String>;
    /// SubD crease/corner arrays at the selector.
    fn subd_creases(&self, object_path: &str, selector: SampleSelector)
        -> (Vec<i32>, Vec<f32>, Vec<i32>, Vec<f32>);
    /// First-sample subdiv parameters: (fvar boundary, boundary, propagate
    /// corners raw value, render levels, viewport levels).
    fn subd_first_sample_params(&self, object_path: &str)
        -> Result<(i32, i32, i32, Option<i32>, Option<i32>), String>;
    fn schema_is_constant(&self, object_path: &str) -> bool;
    fn uvs_is_constant(&self, object_path: &str) -> Option<bool>;
    fn normals_is_constant(&self, object_path: &str) -> Option<bool>;
    fn crease_props_animated(&self, object_path: &str) -> bool;
    fn has_animated_geom_params(&self, object_path: &str) -> bool;
    // Scene / kernel hooks.
    fn existing_materials(&self) -> Vec<String>;
    fn create_material(&mut self, name: &str);
    fn assign_material_slot(&mut self, object_name: &str, material_name: &str, slot: i32);
    fn set_active_material(&mut self, object_name: &str, actcol: i32);
    fn read_generated_coordinates(&mut self, mesh: &mut Mesh, selector: SampleSelector);
    fn read_custom_data(&mut self, mesh: &mut Mesh, selector: SampleSelector);
    fn read_velocity(&mut self, mesh: &mut Mesh, velocities: &[[f32; 3]], scale: f32);
    fn read_active_and_default_color_attributes(&mut self, mesh: &mut Mesh, selector: SampleSelector);
    fn mesh_validate(&mut self, mesh: &mut Mesh);
    fn mesh_calc_edges(&mut self, mesh: &mut Mesh);
    fn add_cache_modifier(&mut self, object_name: &str);
    fn add_subdiv_modifier(&mut self, object_name: &str, subdiv: &SubsurfModifierData);
}

#[derive(Clone, Copy, Debug)]
pub struct SubsurfModifierData {
    pub uv_smooth: i16,
    pub boundary_smooth: i16,
    pub levels: i16,
    pub render_levels: i16,
}
impl Default for SubsurfModifierData {
    fn default() -> Self {
        // DNA defaults: PRESERVE_BOUNDARIES / ALL.
        Self { uv_smooth: SUBSURF_UV_SMOOTH_PRESERVE_BOUNDARIES,
               boundary_smooth: SUBSURF_BOUNDARY_SMOOTH_ALL, levels: 1, render_levels: 2 }
    }
}

/// utils::get_face_set_names — sorted child face-set names.
pub fn get_face_set_names<P: AbcMeshDataProvider>(provider: &P, object_path: &str) -> Vec<String> {
    let mut names = provider.face_set_names(object_path);
    names.sort();
    names
}

/// utils::assign_materials — one slot per face set, creating materials as
/// needed; skipped entirely when empty or above MAXMAT.
pub fn assign_materials<P: AbcMeshDataProvider>(
    provider: &mut P, object_name: &str, object_path: &str,
) -> usize {
    let face_sets = get_face_set_names(provider, object_path);
    if face_sets.is_empty() || face_sets.len() > MAXMAT {
        return 0;
    }
    let mut known: HashMap<String, ()> =
        provider.existing_materials().into_iter().map(|n| (n, ())).collect();
    let mut current_mat = 0i32;
    for mat_name in &face_sets {
        current_mat += 1;
        if !known.contains_key(mat_name) {
            provider.create_material(mat_name);
            known.insert(mat_name.clone(), ());
        }
        provider.assign_material_slot(object_name, mat_name, current_mat);
    }
    if current_mat > 0 {
        provider.set_active_material(object_name, 1);
    }
    face_sets.len()
}

/// utils::read_face_set_sample — fill material_index (zeroed first); invalid
/// face sets and overflowing indices stop that set, not the whole read.
pub fn read_face_set_sample<P: AbcMeshDataProvider>(
    provider: &P, mesh: &mut Mesh, selector: SampleSelector, object_path: &str,
) {
    if mesh.faces_num() == 0 {
        return;
    }
    let face_sets = get_face_set_names(provider, object_path);
    if face_sets.is_empty() || face_sets.len() > MAXMAT {
        return;
    }
    mesh.material_indices = vec![0; mesh.faces_num()];
    let mut current_mat = 0i32;
    for grp_name in &face_sets {
        current_mat += 1;
        let Some(group_faces) = provider.face_set_faces(object_path, grp_name, selector) else {
            continue;
        };
        for &pos in &group_faces {
            if !index_in_range(pos as i64, mesh.material_indices.len()) {
                break;
            }
            mesh.material_indices[pos as usize] = current_mat - 1;
        }
    }
}

/// utils::has_animated_face_sets.
pub fn has_animated_face_sets<P: AbcMeshDataProvider>(provider: &P, object_path: &str) -> bool {
    get_face_set_names(provider, object_path)
        .iter()
        .any(|name| !provider.face_set_is_constant(object_path, name))
}

fn read_mverts_interp(mesh: &mut Mesh, positions: &[[f32; 3]], ceil: &[[f32; 3]], weight: f64) {
    for (i, floor_pos) in positions.iter().enumerate() {
        if i >= mesh.vert_positions.len() || i >= ceil.len() {
            break;
        }
        let w = weight as f32;
        let tmp = [
            floor_pos[0] + (ceil[i][0] - floor_pos[0]) * w,
            floor_pos[1] + (ceil[i][1] - floor_pos[1]) * w,
            floor_pos[2] + (ceil[i][2] - floor_pos[2]) * w,
        ];
        mesh.vert_positions[i] = copy_zup_from_yup(tmp);
    }
    mesh.positions_changed = true;
}

fn read_mverts(mesh: &mut Mesh, mesh_data: &AbcMeshData) {
    if let Some(settings) = &mesh_data.interpolation_settings {
        if let Some(ceil) = &mesh_data.ceil_positions {
            read_mverts_interp(mesh, &mesh_data.positions, ceil, settings.weight);
            return;
        }
    }
    for (i, pos) in mesh_data.positions.iter().enumerate() {
        if i >= mesh.vert_positions.len() {
            break;
        }
        mesh.vert_positions[i] = copy_zup_from_yup(*pos);
    }
    mesh.positions_changed = true;
}

/// read_mpolys — reversed loop order, UV lookup with bounds guards, duplicate
/// vertex face detection triggering a destructive validate. Returns true when
/// invalid geometry was found (modifier error message set upstream).
pub fn read_mpolys<P: AbcMeshDataProvider>(
    provider: &mut P, mesh: &mut Mesh, mesh_data: &AbcMeshData, do_uvs: bool,
) -> bool {
    let corners_num = mesh_data.face_indices.len() as i64;
    let do_uvs = do_uvs && mesh_data.uvs.is_some() && mesh_data.uvs_indices.is_some();
    let do_uvs_per_loop = do_uvs && mesh_data.uv_scope == AbcUvScope::Loop;
    if do_uvs {
        mesh.uv_map = vec![[0.0; 2]; mesh.corners_num()];
        mesh.uv_map_name = mesh_data.uv_name.clone();
    }
    let mut loop_index: i64 = 0;
    for (i, &count) in mesh_data.face_counts.iter().enumerate() {
        if i >= mesh.face_offsets.len() {
            break;
        }
        let mut face_size = count as i64;
        mesh.face_offsets[i] = loop_index as i32;
        let mut rev_loop_index = if face_size > 0 && face_size <= corners_num - loop_index {
            loop_index + (face_size - 1)
        } else {
            face_size = 0;
            loop_index
        };
        for _ in 0..face_size {
            let mut vert = mesh_data.face_indices[loop_index as usize];
            if !index_in_range(vert as i64, mesh.verts_num()) {
                vert = 0;
            }
            if index_in_range(rev_loop_index, mesh.corner_verts.len()) {
                mesh.corner_verts[rev_loop_index as usize] = vert;
            }
            if do_uvs {
                // Vertex scope upstream always looks up index 0 (last_vertex_index).
                let lookup_index = if do_uvs_per_loop { loop_index } else { 0 };
                let uvs = mesh_data.uvs.as_ref().unwrap();
                let uvs_indices = mesh_data.uvs_indices.as_ref().unwrap();
                if index_in_range(lookup_index, uvs_indices.len()) {
                    let uv_index = uvs_indices[lookup_index as usize] as i64;
                    if index_in_range(uv_index, uvs.len())
                        && index_in_range(rev_loop_index, mesh.uv_map.len())
                    {
                        mesh.uv_map[rev_loop_index as usize] = uvs[uv_index as usize];
                    }
                }
            }
            loop_index += 1;
            rev_loop_index -= 1;
        }
    }
    // Faces with duplicate vertex indices need a destructive validate.
    let mut invalid = false;
    for face in 0..mesh.faces_num() {
        let (start, end) = mesh.face_range(face);
        let verts = &mesh.corner_verts[start..end];
        for a in 0..verts.len() {
            if verts[a + 1..].contains(&verts[a]) {
                invalid = true;
            }
        }
    }
    if invalid {
        provider.mesh_validate(mesh);
    }
    provider.mesh_calc_edges(mesh);
    invalid
}

fn process_loop_normals(mesh: &mut Mesh, loop_normals: &[[f32; 3]]) {
    if loop_normals.is_empty() || loop_normals.len() != mesh.corners_num() {
        // Absence (or unmappable count, e.g. Houdini fluid replacement) = smooth.
        return;
    }
    let mut corner_normals = vec![[0.0f32; 3]; loop_normals.len()];
    let mut abc_index = 0usize;
    for face in 0..mesh.faces_num() {
        let (start, end) = mesh.face_range(face);
        for j in (start..end).rev() {
            corner_normals[j] = copy_zup_from_yup(loop_normals[abc_index]);
            abc_index += 1;
        }
    }
    mesh.corner_normals = Some(corner_normals);
}

fn process_vertex_normals(mesh: &mut Mesh, vertex_normals: &[[f32; 3]]) {
    if vertex_normals.is_empty() {
        return;
    }
    mesh.vert_normals =
        Some(vertex_normals.iter().map(|n| copy_zup_from_yup(*n)).collect());
}

/// process_normals — scope dispatch; constant/uniform/unknown means smooth.
pub fn process_normals(mesh: &mut Mesh, mesh_data: &AbcMeshData) {
    let Some(normals) = &mesh_data.normals else { return };
    match mesh_data.normals_scope {
        GeometryScope::FaceVarying => process_loop_normals(mesh, normals),
        GeometryScope::Vertex | GeometryScope::Varying => {
            process_vertex_normals(mesh, normals)
        }
        GeometryScope::Constant | GeometryScope::Uniform | GeometryScope::Unknown => {}
    }
}

/// samples_have_same_topology — counters, then connectivity equality.
pub fn samples_have_same_topology(a: &AbcMeshData, b: &AbcMeshData) -> bool {
    a.positions.len() == b.positions.len()
        && a.face_counts == b.face_counts
        && a.face_indices == b.face_indices
}

/// topology_changed — counters, single-sample shortcut (unless file
/// sequence), then reversed connectivity comparison with bounds guards.
pub fn topology_changed(
    mesh_data: &AbcMeshData, existing: &Mesh, is_reading_a_file_sequence: bool,
) -> bool {
    if mesh_data.positions.len() != existing.verts_num()
        || mesh_data.face_counts.len() != existing.faces_num()
        || mesh_data.face_indices.len() != existing.corners_num()
    {
        return true;
    }
    if !is_reading_a_file_sequence
        && mesh_data.face_indices_num_samples == 1
        && mesh_data.face_counts_num_samples == 1
    {
        return false;
    }
    let abc_corners = mesh_data.face_indices.len() as i64;
    let mesh_corners = existing.corners_num() as i64;
    let mut abc_index: i64 = 0;
    for (i, &count) in mesh_data.face_counts.iter().enumerate() {
        if existing.face_offsets[i] as i64 != abc_index {
            return true;
        }
        let face_size = count as i64;
        if face_size < 0
            || face_size > abc_corners - abc_index
            || face_size > mesh_corners - abc_index
        {
            return true;
        }
        let mut rev = abc_index + if face_size > 0 { face_size - 1 } else { 0 };
        for _ in 0..face_size {
            if existing.corner_verts[rev as usize]
                != mesh_data.face_indices[abc_index as usize]
            {
                return true;
            }
            abc_index += 1;
            rev -= 1;
        }
    }
    false
}

/// read_mesh_sample — validation, topology-driven new mesh, flag-gated reads.
/// Returns (mesh, replaced_existing, error_message).
pub fn read_mesh_sample<P: AbcMeshDataProvider>(
    provider: &mut P,
    mesh_data: &AbcMeshData,
    selector: SampleSelector,
    read_params: &AbcReadGeometryParams,
    existing_mesh: Mesh,
    is_reading_a_file_sequence: bool,
) -> (Mesh, bool, Option<String>) {
    let poly_count = mesh_data.face_counts.len();
    let loop_count = mesh_data.face_indices.len();
    let vert_count = mesh_data.positions.len();
    if poly_count > i32::MAX as usize
        || loop_count > i32::MAX as usize
        || vert_count > i32::MAX as usize
    {
        return (existing_mesh, false,
                Some("Mesh too large; more detail on the console".into()));
    }
    if poly_count > 0 && loop_count < poly_count * 2 {
        return (existing_mesh, false,
                Some("Invalid mesh; more detail on the console".into()));
    }
    let mut read_flag = read_params.read_flag;
    let mut error: Option<String> = None;
    let (mut mesh, replaced) =
        if topology_changed(mesh_data, &existing_mesh, is_reading_a_file_sequence) {
            read_flag |= MOD_MESHSEQ_READ_ALL;
            (Mesh {
                name: existing_mesh.name.clone(),
                vert_positions: vec![[0.0; 3]; vert_count],
                face_offsets: vec![0; poly_count],
                corner_verts: vec![0; loop_count],
                ..Default::default()
            }, true)
        } else {
            if mesh_data.face_counts.len() != existing_mesh.faces_num()
                || mesh_data.face_indices.len() != existing_mesh.corners_num()
            {
                read_flag = MOD_MESHSEQ_READ_VERT;
                error = Some("Topology has changed, perhaps by triangulating the mesh. \
                              Only vertices will be read!"
                    .into());
            }
            (existing_mesh, false)
        };
    let do_uvs = read_flag & MOD_MESHSEQ_READ_UV != 0 && mesh_data.uv_scope != AbcUvScope::None;
    if read_flag & MOD_MESHSEQ_READ_VERT != 0 {
        read_mverts(&mut mesh, mesh_data);
        provider.read_generated_coordinates(&mut mesh, selector);
    }
    if read_flag & MOD_MESHSEQ_READ_POLY != 0 {
        if read_mpolys(provider, &mut mesh, mesh_data, do_uvs) && error.is_none() {
            error = Some("Mesh has invalid geometry".into());
        }
        process_normals(&mut mesh, mesh_data);
    }
    if read_flag & (MOD_MESHSEQ_READ_UV | MOD_MESHSEQ_READ_COLOR) != 0 {
        provider.read_custom_data(&mut mesh, selector);
    }
    if let Some(velocities) = &mesh_data.velocities {
        provider.read_velocity(&mut mesh, velocities, read_params.velocity_scale);
    }
    (mesh, replaced, error)
}

/// has_animations<IPolyMeshSchema>.
pub fn has_animations_poly<P: AbcMeshDataProvider>(
    provider: &P, object_path: &str, settings: &ImportSettings,
) -> bool {
    if settings.is_sequence || !provider.schema_is_constant(object_path) {
        return true;
    }
    if has_animated_face_sets(provider, object_path) {
        return true;
    }
    if provider.uvs_is_constant(object_path) == Some(false) {
        return true;
    }
    if provider.normals_is_constant(object_path) == Some(false) {
        return true;
    }
    provider.has_animated_geom_params(object_path)
}

/// has_animations<ISubDSchema> — adds animated crease/corner properties.
pub fn has_animations_subd<P: AbcMeshDataProvider>(
    provider: &P, object_path: &str, settings: &ImportSettings,
) -> bool {
    if settings.is_sequence || !provider.schema_is_constant(object_path) {
        return true;
    }
    if has_animated_face_sets(provider, object_path) {
        return true;
    }
    if provider.uvs_is_constant(object_path) == Some(false) {
        return true;
    }
    if provider.crease_props_animated(object_path) {
        return true;
    }
    provider.has_animated_geom_params(object_path)
}

/// read_vertex_creases — corner sharpnesses to crease_vert, clamped 0..1;
/// pre-4.4 archives stored crease values directly.
pub fn read_vertex_creases(
    mesh: &mut Mesh, indices: &[i32], sharpnesses: &[f32], prior_44: bool,
) {
    if indices.len() != sharpnesses.len() || indices.is_empty() {
        return;
    }
    mesh.crease_vert = vec![0.0; mesh.verts_num()];
    for (i, &idx) in indices.iter().enumerate() {
        if !index_in_range(idx as i64, mesh.verts_num()) {
            continue;
        }
        let crease = if prior_44 { sharpnesses[i] } else { sharpness_to_crease(sharpnesses[i]) };
        mesh.crease_vert[idx as usize] = crease.clamp(0.0, 1.0);
    }
}

/// read_edge_creases — index pairs matched against mesh edges (unordered).
pub fn read_edge_creases(
    mesh: &mut Mesh, indices: &[i32], sharpnesses: &[f32], prior_44: bool,
) {
    let mut edge_hash: HashMap<(i32, i32), usize> = HashMap::new();
    for (i, edge) in mesh.edges.iter().enumerate() {
        edge_hash.insert((edge[0].min(edge[1]), edge[0].max(edge[1])), i);
    }
    if mesh.crease_edge.len() != mesh.edges.len() {
        mesh.crease_edge = vec![0.0; mesh.edges.len()];
    }
    let mut s = 0usize;
    let mut i = 0usize;
    while i + 1 < indices.len() && s < sharpnesses.len() {
        let (v1, v2) = (indices[i], indices[i + 1]);
        if let Some(&index) = edge_hash.get(&(v1.min(v2), v1.max(v2))) {
            let crease =
                if prior_44 { sharpnesses[s] } else { sharpness_to_crease(sharpnesses[s]) };
            mesh.crease_edge[index] = crease.clamp(0.0, 1.0);
        }
        i += 2;
        s += 1;
    }
}

/// add_subdiv_modifier parameter mapping. Confusingly, ALL is NONE and NONE
/// is ALL for face-varying boundary interpolation.
pub fn subdiv_modifier_from_params(
    fvar_boundary: i32,
    boundary: i32,
    propagate_corners_raw: i32,
    render_levels: Option<i32>,
    viewport_levels: Option<i32>,
) -> SubsurfModifierData {
    let mut subdiv = SubsurfModifierData::default();
    let propagate_corners = propagate_corners_raw > 0;
    subdiv.uv_smooth = match fvar_boundary {
        ABC_FVAR_ALL => SUBSURF_UV_SMOOTH_NONE,
        ABC_FVAR_EDGE_AND_CORNERS => {
            if propagate_corners {
                SUBSURF_UV_SMOOTH_PRESERVE_CORNERS_JUNCTIONS_AND_CONCAVE
            } else {
                SUBSURF_UV_SMOOTH_PRESERVE_CORNERS
            }
        }
        ABC_FVAR_NONE => SUBSURF_UV_SMOOTH_ALL,
        ABC_FVAR_BOUNDARIES => SUBSURF_UV_SMOOTH_PRESERVE_BOUNDARIES,
        _ => subdiv.uv_smooth,
    };
    subdiv.boundary_smooth = match boundary {
        ABC_BOUNDARY_NONE => subdiv.boundary_smooth, // No Blender concept.
        ABC_BOUNDARY_EDGE_AND_CORNERS => SUBSURF_BOUNDARY_SMOOTH_PRESERVE_CORNERS,
        ABC_BOUNDARY_EDGE_ONLY => SUBSURF_BOUNDARY_SMOOTH_ALL,
        _ => subdiv.boundary_smooth,
    };
    if let (Some(render), Some(viewport)) = (render_levels, viewport_levels) {
        subdiv.render_levels = render as i16;
        subdiv.levels = viewport as i16;
    }
    subdiv
}

#[derive(Clone, Debug)]
pub struct AbcMeshReader {
    pub object_name: String,
    pub data_name: String,
    pub object_path: String,
    pub object_type: i32,
    pub schema_valid: bool,
    pub settings: ImportSettings,
    pub is_reading_a_file_sequence: bool,
    pub refcount: i32,
}
impl AbcMeshReader {
    pub fn new<P: AbcMeshDataProvider>(
        provider: &P, object_name: &str, object_path: &str, settings: ImportSettings,
    ) -> Self {
        let mut settings = settings;
        settings.read_flag |= MOD_MESHSEQ_READ_ALL;
        Self {
            object_name: object_name.into(),
            data_name: object_name.into(),
            object_path: object_path.into(),
            object_type: OB_MESH,
            schema_valid: provider.poly_schema_valid(object_path),
            is_reading_a_file_sequence: settings.is_sequence,
            settings,
            refcount: 0,
        }
    }
    pub fn valid(&self) -> bool { self.schema_valid }
    pub fn accepts_object_type<P: AbcMeshDataProvider>(
        &self, provider: &P, object_type: i32,
    ) -> Result<(), String> {
        if !provider.header_is_poly_mesh(&self.object_path) {
            return Err("Object type mismatch, Alembic object path pointed to PolyMesh \
                        when importing, but not any more"
                .into());
        }
        if object_type != OB_MESH {
            return Err("Object type mismatch, Alembic object path points to PolyMesh".into());
        }
        Ok(())
    }
    pub fn topology_changed<P: AbcMeshDataProvider>(
        &self, provider: &mut P, existing: &Mesh, selector: SampleSelector,
    ) -> bool {
        let params = AbcReadGeometryParams::default();
        match provider.extract_poly_mesh_data(&self.object_path, selector, &params, true) {
            Ok(data) => topology_changed(&data, existing, self.is_reading_a_file_sequence),
            Err(_) => false,
        }
    }
    pub fn read_mesh<P: AbcMeshDataProvider>(
        &self,
        provider: &mut P,
        existing_mesh: Mesh,
        selector: SampleSelector,
        read_params: &AbcReadGeometryParams,
    ) -> (Mesh, Option<String>) {
        let data = match provider.extract_poly_mesh_data(
            &self.object_path, selector, read_params, false,
        ) {
            Ok(data) => data,
            Err(_) => {
                return (existing_mesh,
                        Some("Error reading mesh sample; more detail on the console".into()))
            }
        };
        let (mut mesh, _, error) = read_mesh_sample(
            provider, &data, selector, read_params, existing_mesh,
            self.is_reading_a_file_sequence,
        );
        if read_params.read_flag & MOD_MESHSEQ_READ_POLY != 0 {
            read_face_set_sample(provider, &mut mesh, selector, &self.object_path);
        }
        (mesh, error)
    }
    /// readObjectData: create mesh/object, materials, read, validate, cache
    /// modifier when animated (or always), color attribute defaults.
    pub fn read_object_data<P: AbcMeshDataProvider>(
        &self, provider: &mut P, selector: SampleSelector,
    ) -> Mesh {
        assign_materials(provider, &self.object_name, &self.object_path);
        let params = AbcReadGeometryParams {
            read_flag: MOD_MESHSEQ_READ_ALL, ..Default::default()
        };
        let empty = Mesh { name: self.data_name.clone(), ..Default::default() };
        let (mut mesh, _) = self.read_mesh(provider, empty, selector, &params);
        if self.settings.validate_meshes {
            provider.mesh_validate(&mut mesh);
        }
        if self.settings.always_add_cache_reader
            || has_animations_poly(provider, &self.object_path, &self.settings)
        {
            provider.add_cache_modifier(&self.object_name);
        }
        provider.read_active_and_default_color_attributes(&mut mesh, selector);
        mesh
    }
}

#[derive(Clone, Debug)]
pub struct AbcSubDReader {
    pub object_name: String,
    pub data_name: String,
    pub object_path: String,
    pub object_type: i32,
    pub schema_valid: bool,
    pub settings: ImportSettings,
    pub is_reading_a_file_sequence: bool,
    pub refcount: i32,
}
impl AbcSubDReader {
    pub fn new<P: AbcMeshDataProvider>(
        provider: &P, object_name: &str, object_path: &str, settings: ImportSettings,
    ) -> Self {
        let mut settings = settings;
        settings.read_flag |= MOD_MESHSEQ_READ_ALL;
        Self {
            object_name: object_name.into(),
            data_name: object_name.into(),
            object_path: object_path.into(),
            object_type: OB_MESH,
            schema_valid: provider.subd_schema_valid(object_path),
            is_reading_a_file_sequence: settings.is_sequence,
            settings,
            refcount: 0,
        }
    }
    pub fn valid(&self) -> bool { self.schema_valid }
    pub fn accepts_object_type<P: AbcMeshDataProvider>(
        &self, provider: &P, object_type: i32,
    ) -> Result<(), String> {
        if !provider.header_is_subd(&self.object_path) {
            return Err("Object type mismatch, Alembic object path pointed to SubD \
                        when importing, but not any more"
                .into());
        }
        if object_type != OB_MESH {
            return Err("Object type mismatch, Alembic object path points to SubD".into());
        }
        Ok(())
    }
    pub fn topology_changed<P: AbcMeshDataProvider>(
        &self, provider: &mut P, existing: &Mesh, selector: SampleSelector,
    ) -> bool {
        let params = AbcReadGeometryParams::default();
        match provider.extract_subd_mesh_data(&self.object_path, selector, &params, true) {
            Ok(data) => topology_changed(&data, existing, self.is_reading_a_file_sequence),
            Err(_) => false,
        }
    }
    pub fn read_mesh<P: AbcMeshDataProvider>(
        &self,
        provider: &mut P,
        existing_mesh: Mesh,
        selector: SampleSelector,
        read_params: &AbcReadGeometryParams,
    ) -> (Mesh, Option<String>) {
        let data = match provider.extract_subd_mesh_data(
            &self.object_path, selector, read_params, false,
        ) {
            Ok(data) => data,
            Err(_) => {
                return (existing_mesh,
                        Some("Error reading mesh sample; more detail on the console".into()))
            }
        };
        let (mut mesh, _, error) = read_mesh_sample(
            provider, &data, selector, read_params, existing_mesh,
            self.is_reading_a_file_sequence,
        );
        let (crease_idx, crease_sharp, corner_idx, corner_sharp) =
            provider.subd_creases(&self.object_path, selector);
        let prior_44 = self.settings.blender_archive_version_prior_44;
        read_edge_creases(&mut mesh, &crease_idx, &crease_sharp, prior_44);
        read_vertex_creases(&mut mesh, &corner_idx, &corner_sharp, prior_44);
        if read_params.read_flag & MOD_MESHSEQ_READ_POLY != 0 {
            read_face_set_sample(provider, &mut mesh, selector, &self.object_path);
        }
        (mesh, error)
    }
    pub fn add_subdiv_modifier<P: AbcMeshDataProvider>(&self, provider: &mut P) {
        // Only the first sample is read; values are unlikely animated.
        let subdiv = match provider.subd_first_sample_params(&self.object_path) {
            Ok((fvar, boundary, propagate, render, viewport)) => {
                subdiv_modifier_from_params(fvar, boundary, propagate, render, viewport)
            }
            Err(_) => SubsurfModifierData::default(),
        };
        provider.add_subdiv_modifier(&self.object_name, &subdiv);
    }
    pub fn read_object_data<P: AbcMeshDataProvider>(
        &self, provider: &mut P, selector: SampleSelector,
    ) -> Mesh {
        assign_materials(provider, &self.object_name, &self.object_path);
        let params = AbcReadGeometryParams {
            read_flag: MOD_MESHSEQ_READ_ALL, ..Default::default()
        };
        let empty = Mesh { name: self.data_name.clone(), ..Default::default() };
        let (mut mesh, _) = self.read_mesh(provider, empty, selector, &params);
        if self.settings.validate_meshes {
            provider.mesh_validate(&mut mesh);
        }
        if self.settings.always_add_cache_reader
            || has_animations_subd(provider, &self.object_path, &self.settings)
        {
            provider.add_cache_modifier(&self.object_name);
        }
        self.add_subdiv_modifier(provider);
        provider.read_active_and_default_color_attributes(&mut mesh, selector);
        mesh
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct Fake {
        data: AbcMeshData,
        face_sets: Vec<(String, Vec<i32>)>,
        constant: bool,
        cache_modifiers: u32,
        subdiv: Option<SubsurfModifierData>,
        created_materials: Vec<String>,
        slots: Vec<(String, i32)>,
    }
    impl AbcMeshDataProvider for Fake {
        fn poly_schema_valid(&self, _p: &str) -> bool { true }
        fn subd_schema_valid(&self, _p: &str) -> bool { true }
        fn header_is_poly_mesh(&self, _p: &str) -> bool { true }
        fn header_is_subd(&self, _p: &str) -> bool { true }
        fn face_set_names(&self, _p: &str) -> Vec<String> {
            self.face_sets.iter().map(|(n, _)| n.clone()).collect()
        }
        fn face_set_faces(&self, _p: &str, name: &str, _s: SampleSelector) -> Option<Vec<i32>> {
            self.face_sets.iter().find(|(n, _)| n == name).map(|(_, f)| f.clone())
        }
        fn face_set_is_constant(&self, _p: &str, _n: &str) -> bool { true }
        fn extract_poly_mesh_data(&mut self, _p: &str, _s: SampleSelector,
                                  _params: &AbcReadGeometryParams, _t: bool)
            -> Result<AbcMeshData, String> { Ok(self.data.clone()) }
        fn extract_subd_mesh_data(&mut self, _p: &str, _s: SampleSelector,
                                  _params: &AbcReadGeometryParams, _t: bool)
            -> Result<AbcMeshData, String> { Ok(self.data.clone()) }
        fn subd_creases(&self, _p: &str, _s: SampleSelector)
            -> (Vec<i32>, Vec<f32>, Vec<i32>, Vec<f32>) {
            (vec![0, 1], vec![10.0], vec![2], vec![2.5])
        }
        fn subd_first_sample_params(&self, _p: &str)
            -> Result<(i32, i32, i32, Option<i32>, Option<i32>), String> {
            Ok((ABC_FVAR_EDGE_AND_CORNERS, ABC_BOUNDARY_EDGE_AND_CORNERS, 1, Some(3), Some(2)))
        }
        fn schema_is_constant(&self, _p: &str) -> bool { self.constant }
        fn uvs_is_constant(&self, _p: &str) -> Option<bool> { Some(true) }
        fn normals_is_constant(&self, _p: &str) -> Option<bool> { Some(true) }
        fn crease_props_animated(&self, _p: &str) -> bool { false }
        fn has_animated_geom_params(&self, _p: &str) -> bool { false }
        fn existing_materials(&self) -> Vec<String> { vec!["Wood".into()] }
        fn create_material(&mut self, name: &str) { self.created_materials.push(name.into()); }
        fn assign_material_slot(&mut self, _o: &str, m: &str, slot: i32) {
            self.slots.push((m.into(), slot));
        }
        fn set_active_material(&mut self, _o: &str, _a: i32) {}
        fn read_generated_coordinates(&mut self, _m: &mut Mesh, _s: SampleSelector) {}
        fn read_custom_data(&mut self, _m: &mut Mesh, _s: SampleSelector) {}
        fn read_velocity(&mut self, _m: &mut Mesh, _v: &[[f32; 3]], _scale: f32) {}
        fn read_active_and_default_color_attributes(&mut self, _m: &mut Mesh, _s: SampleSelector) {}
        fn mesh_validate(&mut self, _m: &mut Mesh) {}
        fn mesh_calc_edges(&mut self, mesh: &mut Mesh) {
            mesh.edges = vec![[0, 1], [1, 2], [2, 0]];
        }
        fn add_cache_modifier(&mut self, _o: &str) { self.cache_modifiers += 1; }
        fn add_subdiv_modifier(&mut self, _o: &str, subdiv: &SubsurfModifierData) {
            self.subdiv = Some(*subdiv);
        }
    }

    fn quad_data() -> AbcMeshData {
        AbcMeshData {
            positions: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0]],
            face_counts: vec![4],
            face_indices: vec![0, 1, 2, 3],
            face_indices_num_samples: 2,
            face_counts_num_samples: 2,
            ..Default::default()
        }
    }

    #[test]
    fn read_all_flag_and_axis() {
        assert_eq!(MOD_MESHSEQ_READ_ALL, 1 | 2 | 4 | 8 | 32);
        assert_eq!(copy_zup_from_yup([1.0, 2.0, 3.0]), [1.0, -3.0, 2.0]);
        assert!((sharpness_to_crease(10.0) - 1.0).abs() < 1e-6);
    }

    #[test]
    fn polys_reversed_and_topology() {
        let mut fake = Fake { data: quad_data(), constant: true, ..Default::default() };
        let params = AbcReadGeometryParams { read_flag: MOD_MESHSEQ_READ_ALL, ..Default::default() };
        let (mesh, replaced, err) = read_mesh_sample(
            &mut fake, &quad_data(), SampleSelector::default(), &params,
            Mesh::default(), false);
        assert!(replaced && err.is_none());
        assert_eq!(mesh.corner_verts, vec![3, 2, 1, 0]);
        assert!(!topology_changed(&quad_data(), &mesh, false));
        let mut changed = quad_data();
        changed.face_indices = vec![0, 1, 3, 2];
        assert!(topology_changed(&changed, &mesh, false));
        // Single-sample shortcut skips connectivity comparison.
        changed.face_indices_num_samples = 1;
        changed.face_counts_num_samples = 1;
        assert!(!topology_changed(&changed, &mesh, false));
        assert!(topology_changed(&changed, &mesh, true));
    }

    #[test]
    fn materials_face_sets_and_reader() {
        let mut fake = Fake {
            data: quad_data(),
            constant: true,
            face_sets: vec![("Wood".into(), vec![0]), ("Metal".into(), vec![])],
            ..Default::default()
        };
        let reader = AbcMeshReader::new(&fake, "Cube", "/Cube", ImportSettings::default());
        assert_eq!(reader.refcount, 0);
        assert!(reader.accepts_object_type(&fake, OB_MESH).is_ok());
        assert!(reader.accepts_object_type(&fake, 2).is_err());
        let mesh = reader.read_object_data(&mut fake, SampleSelector::default());
        assert_eq!(fake.created_materials, vec!["Metal".to_string()]);
        assert_eq!(fake.slots, vec![("Metal".into(), 1), ("Wood".into(), 2)]);
        assert_eq!(mesh.material_indices, vec![1]);
        assert_eq!(fake.cache_modifiers, 0); // constant schema, no animation
    }

    #[test]
    fn subd_creases_and_modifier_mapping() {
        // ALL<->NONE inversion.
        let s = subdiv_modifier_from_params(ABC_FVAR_ALL, ABC_BOUNDARY_EDGE_ONLY, 0, None, None);
        assert_eq!(s.uv_smooth, SUBSURF_UV_SMOOTH_NONE);
        assert_eq!(s.boundary_smooth, SUBSURF_BOUNDARY_SMOOTH_ALL);
        let s = subdiv_modifier_from_params(ABC_FVAR_NONE, ABC_BOUNDARY_NONE, -1, Some(4), Some(2));
        assert_eq!(s.uv_smooth, SUBSURF_UV_SMOOTH_ALL);
        assert_eq!((s.levels, s.render_levels), (2, 4));

        let mut fake = Fake { data: quad_data(), constant: false, ..Default::default() };
        let reader = AbcSubDReader::new(&fake, "Cube", "/Cube", ImportSettings::default());
        let mesh = reader.read_object_data(&mut fake, SampleSelector::default());
        assert_eq!(fake.cache_modifiers, 1); // non-constant schema
        let subdiv = fake.subdiv.unwrap();
        assert_eq!(subdiv.uv_smooth, SUBSURF_UV_SMOOTH_PRESERVE_CORNERS_JUNCTIONS_AND_CONCAVE);
        assert_eq!(subdiv.boundary_smooth, SUBSURF_BOUNDARY_SMOOTH_PRESERVE_CORNERS);
        assert_eq!((subdiv.levels, subdiv.render_levels), (2, 3));
        assert!((mesh.crease_edge[0] - 1.0).abs() < 1e-6);
        assert!((mesh.crease_vert[2] - 0.5).abs() < 1e-6);
    }

    #[test]
    fn interpolation_and_invalid_mesh() {
        let mut data = quad_data();
        data.ceil_positions = Some(vec![[2.0, 0.0, 0.0]; 4]);
        data.interpolation_settings =
            Some(SampleInterpolationSettings { ceil_index: 1, weight: 0.5 });
        let mut fake = Fake::default();
        let params = AbcReadGeometryParams { read_flag: MOD_MESHSEQ_READ_ALL, ..Default::default() };
        let (mesh, _, _) = read_mesh_sample(
            &mut fake, &data, SampleSelector::default(), &params, Mesh::default(), false);
        assert_eq!(mesh.vert_positions[0], [1.0, 0.0, 0.0]);

        let mut bad = quad_data();
        bad.face_counts = vec![4, 4, 4];
        let (mesh, replaced, err) = read_mesh_sample(
            &mut fake, &bad, SampleSelector::default(), &params, Mesh::default(), false);
        assert!(!replaced && err.unwrap().contains("Invalid mesh"));
        assert_eq!(mesh.verts_num(), 0);
    }
}

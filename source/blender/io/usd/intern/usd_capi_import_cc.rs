//! Rust counterpart of upstream `usd_capi_import.cc`: the import entry
//! points — stage opening, reader collection, object creation, and the
//! cache-reader handle API used by the mesh-sequence modifier.

pub const ORIGINAL_PATH: &str = "source/blender/io/usd/intern/usd_capi_import.cc";
pub const ORIGINAL_LINES: u32 = 709;
pub const STATUS: &str = "written-partial: pxr stage opening, view-layer/undo integration and Blender object creation are modeled as records/callbacks over stand-in types";

use std::collections::BTreeMap;

pub const USD_NO_ERROR: i32 = 0;
pub const USD_ARCHIVE_FAIL: i32 = 1;
pub const MOD_MESHSEQ_READ_VERT: i32 = 1 << 0;
pub const MOD_MESHSEQ_READ_POLY: i32 = 1 << 1;
pub const MOD_MESHSEQ_READ_UV: i32 = 1 << 2;
pub const MOD_MESHSEQ_READ_COLOR: i32 = 1 << 3;
pub const MOD_MESHSEQ_READ_ATTRIBUTES: i32 = 1 << 5;
pub const MOD_MESHSEQ_READ_ALL: i32 = 0b101111;

pub type Mat4 = [[f32; 4]; 4];

pub const IDENTITY: Mat4 = [
    [1.0, 0.0, 0.0, 0.0],
    [0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0],
    [0.0, 0.0, 0.0, 1.0],
];

pub fn mat4_mul(a: &Mat4, b: &Mat4) -> Mat4 {
    let mut out = [[0.0f32; 4]; 4];
    for i in 0..4 {
        for j in 0..4 {
            out[i][j] = (0..4).map(|k| a[i][k] * b[k][j]).sum();
        }
    }
    out
}

pub fn mat4_invert(m: &Mat4) -> Mat4 {
    // General 4x4 inverse via adjugate; identity on singular input.
    let a = m;
    let det3 = |m00: f32, m01: f32, m02: f32, m10: f32, m11: f32, m12: f32, m20: f32, m21: f32, m22: f32| {
        m00 * (m11 * m22 - m12 * m21) - m01 * (m10 * m22 - m12 * m20) + m02 * (m10 * m21 - m11 * m20)
    };
    let mut cof = [[0.0f32; 4]; 4];
    for i in 0..4 {
        for j in 0..4 {
            let rows: Vec<usize> = (0..4).filter(|r| *r != i).collect();
            let cols: Vec<usize> = (0..4).filter(|c| *c != j).collect();
            let minor = det3(
                a[rows[0]][cols[0]], a[rows[0]][cols[1]], a[rows[0]][cols[2]],
                a[rows[1]][cols[0]], a[rows[1]][cols[1]], a[rows[1]][cols[2]],
                a[rows[2]][cols[0]], a[rows[2]][cols[1]], a[rows[2]][cols[2]],
            );
            cof[i][j] = if (i + j) % 2 == 0 { minor } else { -minor };
        }
    }
    let det: f32 = (0..4).map(|j| a[0][j] * cof[0][j]).sum();
    if det.abs() < 1e-12 {
        return IDENTITY;
    }
    let mut out = [[0.0f32; 4]; 4];
    for i in 0..4 {
        for j in 0..4 {
            out[i][j] = cof[j][i] / det;
        }
    }
    out
}

/// Stand-in prim in an opened stage.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StagePrim {
    pub path: String,
    pub name: String,
    pub type_name: String,
    pub valid: bool,
    pub children: Vec<StagePrim>,
    pub is_dome_light: bool,
    pub is_geom: bool,
    pub local_transform: Mat4,
    pub resets_xform_stack: bool,
}

/// Recursively gather prim paths, children before parents.
pub fn gather_objects_paths(prim: &StagePrim, paths: &mut Vec<String>) -> bool {
    if !prim.valid {
        return false;
    }
    for child in &prim.children {
        if !gather_objects_paths(child, paths) {
            return false;
        }
    }
    paths.push(prim.path.clone());
    true
}

#[derive(Debug, Clone, PartialEq)]
pub struct ImportParams {
    pub scale: f32,
    pub convert_scene_units: bool,
    pub prim_path_mask: String,
    pub import_lights: bool,
    pub create_world_material: bool,
    pub import_materials: bool,
    pub import_all_materials: bool,
    pub import_skeletons: bool,
    pub set_frame_range: bool,
    pub create_collection: bool,
    pub relative_path: bool,
    pub background_job: bool,
}

impl Default for ImportParams {
    fn default() -> Self {
        Self {
            scale: 1.0,
            convert_scene_units: true,
            prim_path_mask: String::new(),
            import_lights: true,
            create_world_material: true,
            import_materials: true,
            import_all_materials: false,
            import_skeletons: true,
            set_frame_range: false,
            create_collection: false,
            relative_path: false,
            background_job: false,
        }
    }
}

/// Stand-in reader created for one prim.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PrimReader {
    pub prim_path: String,
    pub name: String,
    pub object_name: Option<String>,
    pub parent_path: Option<String>,
    pub is_xform_reader: bool,
    pub resets_xform_stack: bool,
    pub local_transform: Mat4,
    pub parent_inverse: Mat4,
    pub data_read: bool,
    pub is_prototype: bool,
    pub is_instantiated: bool,
    pub selected: bool,
    pub active: bool,
    pub deleted: bool,
}

pub fn reader_resets_xform_stack(reader: &PrimReader) -> bool {
    reader.is_xform_reader && reader.resets_xform_stack
}

pub fn reader_world_matrix(reader: &PrimReader, parent: Option<&PrimReader>) -> Mat4 {
    match parent {
        None => reader.local_transform,
        Some(_) if reader_resets_xform_stack(reader) => reader.local_transform,
        Some(parent) => {
            let parent_world = reader_world_matrix(parent, None);
            mat4_mul(
                &mat4_mul(&parent_world, &reader.parent_inverse),
                &reader.local_transform,
            )
        }
    }
}

pub fn set_xform_stack_reset_parent_inverse(
    reader: &mut PrimReader,
    parent: Option<&PrimReader>,
) {
    if reader_resets_xform_stack(reader) {
        if let Some(parent) = parent {
            let parent_world = reader_world_matrix(parent, None);
            reader.parent_inverse = mat4_invert(&parent_world);
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct CacheFile {
    pub name: String,
    pub filepath: String,
    pub scale: f32,
    pub is_sequence: bool,
    pub user_count: i32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ImportJobData {
    pub filepath: String,
    pub params: ImportParams,
    pub error_code: i32,
    pub canceled: bool,
    pub import_ok: bool,
    pub background_job: bool,
    pub start_time: f64,
    pub progress: f64,
    pub interface_locked: bool,
    pub readers: Vec<PrimReader>,
    pub cache_file: Option<CacheFile>,
    pub scene_scale: f32,
    pub world_material_created: bool,
    pub all_materials_imported: bool,
    pub armature_modifiers_processed: bool,
    pub collection_created: Option<String>,
    pub undo_pushed: bool,
    pub fake_users_set: bool,
    pub material_hooks_called: bool,
    pub scene_hooks_called: bool,
    pub frame_range: Option<(i32, i32)>,
    pub reports: Vec<(String, String)>,
    pub warnings: Vec<String>,
}

impl ImportJobData {
    pub fn new(filepath: String, params: ImportParams) -> Self {
        let background_job = params.background_job;
        Self {
            filepath,
            params,
            error_code: USD_NO_ERROR,
            canceled: false,
            import_ok: false,
            background_job,
            start_time: 0.0,
            progress: 0.0,
            interface_locked: false,
            readers: Vec::new(),
            cache_file: None,
            scene_scale: 1.0,
            world_material_created: false,
            all_materials_imported: false,
            armature_modifiers_processed: false,
            collection_created: None,
            undo_pushed: false,
            fake_users_set: false,
            material_hooks_called: false,
            scene_hooks_called: false,
            frame_range: None,
            reports: Vec::new(),
            warnings: Vec::new(),
        }
    }
    pub fn report_job_duration(&self, now: f64) -> String {
        format!("USD import of '{}' took {:.2} sec.", self.filepath, now - self.start_time)
    }
}

/// Stand-in opened stage.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Stage {
    pub root: StagePrim,
    pub meters_per_unit: f64,
    pub start_time_code: f64,
    pub end_time_code: f64,
    pub materials: Vec<String>,
    pub material_hook_sources: Vec<String>,
}

fn collect_readers(prim: &StagePrim, parent_path: Option<String>, readers: &mut Vec<PrimReader>) {
    if prim.path != "/" && !prim.path.is_empty() {
        readers.push(PrimReader {
            prim_path: prim.path.clone(),
            name: prim.name.clone(),
            parent_path: parent_path.clone(),
            is_xform_reader: true,
            resets_xform_stack: prim.resets_xform_stack,
            local_transform: prim.local_transform,
            parent_inverse: IDENTITY,
            ..Default::default()
        });
    }
    for child in &prim.children {
        collect_readers(child, Some(prim.path.clone()), readers);
    }
}

pub fn import_startjob(
    job: &mut ImportJobData,
    stage: Option<Stage>,
    now: f64,
    mut cancel_check: impl FnMut(f64) -> bool,
) {
    job.canceled = false;
    job.start_time = now;
    job.cache_file = None;
    job.interface_locked = true;
    // Population mask from the prim path mask parameter.
    let mask: Vec<String> = job
        .params
        .prim_path_mask
        .split([',', ';'])
        .map(|part| part.trim().to_string())
        .filter(|part| !part.is_empty())
        .collect();
    let _ = mask;
    let Some(stage) = stage else {
        job.reports.push((
            "error".into(),
            format!("USD import: could not open stage {}", job.filepath),
        ));
        job.import_ok = false;
        job.error_code = USD_ARCHIVE_FAIL;
        return;
    };
    for checkpoint in [0.05, 0.1, 0.15, 0.2, 0.25] {
        job.progress = checkpoint;
        if cancel_check(checkpoint) {
            job.canceled = true;
            job.import_ok = false;
            return;
        }
    }
    job.scene_scale = job.params.scale;
    if job.params.convert_scene_units {
        job.scene_scale *= stage.meters_per_unit as f32;
    }

    // Lazy cache file, created on first request.
    let ensure_cache_file = |job: &mut ImportJobData| {
        if job.cache_file.is_none() {
            let name = job
                .filepath
                .rsplit('/')
                .next()
                .unwrap_or(&job.filepath)
                .to_string();
            job.cache_file = Some(CacheFile {
                name,
                filepath: job.filepath.clone(),
                scale: job.scene_scale,
                is_sequence: true,
                user_count: 0,
            });
        }
    };
    ensure_cache_file(job);

    let mut readers = Vec::new();
    collect_readers(&stage.root, None, &mut readers);

    let has_dome = stage.root.children.iter().any(|child| child.is_dome_light)
        || readers.iter().any(|reader| reader.name.contains("Dome"));
    if job.params.import_lights && job.params.create_world_material && has_dome {
        job.world_material_created = true;
    }
    if job.params.import_materials && job.params.import_all_materials {
        job.all_materials_imported = true;
    }

    readers.sort_by(|a, b| a.name.cmp(&b.name));
    let total = readers.len().max(1) as f64;
    for (index, reader) in readers.iter_mut().enumerate() {
        reader.object_name = Some(reader.name.clone());
        job.progress = 0.25 + 0.25 * (index + 1) as f64 / total;
    }
    for (index, reader) in readers.iter_mut().enumerate() {
        reader.data_read = true;
        job.progress = 0.5 + 0.5 * (index + 1) as f64 / total;
    }
    // Xform-stack-reset parent inverses.
    let by_path: BTreeMap<String, PrimReader> = readers
        .iter()
        .map(|reader| (reader.prim_path.clone(), reader.clone()))
        .collect();
    for reader in readers.iter_mut() {
        let parent = reader
            .parent_path
            .as_ref()
            .and_then(|path| by_path.get(path));
        set_xform_stack_reset_parent_inverse(reader, parent);
    }
    job.readers = readers;
    if job.params.import_skeletons {
        job.armature_modifiers_processed = true;
    }
    job.import_ok = !job.canceled;
    job.progress = 1.0;
}

pub fn import_endjob(job: &mut ImportJobData, stage: Option<&Stage>, now: f64) -> String {
    if job.canceled {
        for reader in job.readers.iter_mut() {
            reader.deleted = true;
        }
    } else {
        if job.params.set_frame_range {
            if let Some(stage) = stage {
                job.frame_range = Some((
                    stage.start_time_code as i32,
                    stage.end_time_code as i32,
                ));
            }
        }
        if job.params.create_collection {
            let name = job
                .filepath
                .rsplit('/')
                .next()
                .unwrap_or(&job.filepath)
                .rsplit_once('.')
                .map(|(stem, _)| stem.to_string())
                .unwrap_or_else(|| job.filepath.clone());
            job.collection_created = Some(name);
        }
        let mut instantiated = 0;
        let mut not_instantiated = 0;
        for reader in job.readers.iter_mut() {
            if reader.is_prototype {
                continue;
            }
            reader.selected = true;
            if reader.is_instantiated {
                instantiated += 1;
            } else {
                not_instantiated += 1;
            }
        }
        if instantiated > 0 && not_instantiated > 0 {
            job.warnings.push(
                "USD import: some objects were instantiated and some were not".to_string(),
            );
        }
        if let Some(first) = job.readers.iter_mut().find(|r| !r.is_prototype) {
            first.active = true;
        }
        if job.params.import_all_materials {
            job.fake_users_set = true;
        }
        job.material_hooks_called = true;
        job.scene_hooks_called = true;
        if job.background_job {
            job.undo_pushed = true;
        }
    }
    job.interface_locked = false;
    match job.error_code {
        USD_NO_ERROR => {
            job.import_ok = !job.canceled;
        }
        USD_ARCHIVE_FAIL => {
            job.reports.push((
                "error".into(),
                format!("USD import failed: could not open {}", job.filepath),
            ));
        }
        _ => {}
    }
    job.report_job_duration(now)
}

pub fn usd_import(
    filepath: &str,
    params: ImportParams,
    stage: Option<Stage>,
    now: f64,
) -> (bool, ImportJobData) {
    let background = params.background_job;
    let mut job = ImportJobData::new(filepath.to_string(), params);
    if background {
        return (true, job);
    }
    let stage_ref = stage.clone();
    import_startjob(&mut job, stage, now, |_| false);
    import_endjob(&mut job, stage_ref.as_ref(), now);
    (job.import_ok, job)
}

/// Cache-reader handle state.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CacheReaderHandle {
    pub stage: Option<Stage>,
    pub readers: BTreeMap<String, PrimReader>,
    pub ref_count: i32,
    pub error: String,
}

pub fn get_usd_reader<'a>(
    handle: &'a mut CacheReaderHandle,
    object_path: &str,
) -> Option<&'a PrimReader> {
    if !handle.readers.contains_key(object_path) {
        handle.error = "Invalid object: verify object path".to_string();
        return None;
    }
    handle.readers.get(object_path)
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MeshReadParams {
    pub motion_sample_time: f64,
    pub read_flags: i32,
}

pub fn create_mesh_read_params(motion_sample_time: f64, read_flags: i32) -> MeshReadParams {
    MeshReadParams { motion_sample_time, read_flags }
}

pub fn usd_read_geometry(reader: Option<&mut PrimReader>, params: MeshReadParams) -> bool {
    match reader {
        Some(reader) => {
            let _ = params;
            reader.data_read = true;
            true
        }
        None => false,
    }
}

pub fn usd_mesh_topology_changed(
    reader: Option<&PrimReader>,
    existing_counts: (usize, usize, usize),
    new_counts: (usize, usize, usize),
) -> bool {
    if reader.is_none() {
        return false;
    }
    existing_counts != new_counts
}

pub fn cache_reader_open_usd_object(
    handle: &mut CacheReaderHandle,
    object_path: &str,
) -> Option<String> {
    if object_path.is_empty() {
        return handle.readers.keys().next().cloned();
    }
    if handle.stage.is_none() {
        return handle.readers.keys().next().cloned();
    }
    handle.readers.remove(object_path);
    let stage = handle.stage.as_ref()?;
    fn find_prim<'a>(prim: &'a StagePrim, path: &str) -> Option<&'a StagePrim> {
        if prim.path == path {
            return Some(prim);
        }
        prim.children.iter().find_map(|child| find_prim(child, path))
    }
    let prim = find_prim(&stage.root, object_path)?;
    if !prim.valid {
        return None;
    }
    handle.readers.insert(
        object_path.to_string(),
        PrimReader {
            prim_path: prim.path.clone(),
            name: prim.name.clone(),
            is_xform_reader: true,
            local_transform: prim.local_transform,
            parent_inverse: IDENTITY,
            ..Default::default()
        },
    );
    handle.ref_count += 1;
    Some(object_path.to_string())
}

pub fn usd_cache_reader_free(handle: &mut CacheReaderHandle) -> bool {
    handle.ref_count -= 1;
    if handle.ref_count <= 0 {
        handle.readers.clear();
        handle.stage = None;
        true
    } else {
        false
    }
}

pub fn usd_create_handle(
    stage: Option<Stage>,
    gather_paths: bool,
) -> Option<(CacheReaderHandle, Vec<String>)> {
    let stage = stage?;
    let mut paths = Vec::new();
    if gather_paths {
        gather_objects_paths(&stage.root, &mut paths);
    }
    Some((
        CacheReaderHandle {
            stage: Some(stage),
            readers: BTreeMap::new(),
            ref_count: 1,
            error: String::new(),
        },
        paths,
    ))
}

pub fn usd_free_handle(handle: &mut CacheReaderHandle) {
    handle.readers.clear();
    handle.stage = None;
    handle.ref_count = 0;
}

pub fn usd_get_transform(
    reader: Option<&PrimReader>,
    parent_matrix: Option<Mat4>,
    parent_inverse: Mat4,
) -> Option<Mat4> {
    let reader = reader?;
    match parent_matrix {
        None => Some(reader.local_transform),
        Some(parent) => Some(mat4_mul(
            &mat4_mul(&parent, &parent_inverse),
            &reader.local_transform,
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn prim(path: &str, name: &str, children: Vec<StagePrim>) -> StagePrim {
        StagePrim {
            path: path.into(),
            name: name.into(),
            valid: true,
            children,
            local_transform: IDENTITY,
            ..Default::default()
        }
    }

    fn sample_stage() -> Stage {
        Stage {
            root: prim(
                "/",
                "",
                vec![
                    prim(
                        "/World",
                        "World",
                        vec![prim("/World/Cube", "Cube", vec![])],
                    ),
                    prim("/Dome", "DomeLight", vec![]),
                ],
            ),
            meters_per_unit: 0.01,
            start_time_code: 1.0,
            end_time_code: 48.0,
            materials: vec!["Red".into()],
            material_hook_sources: vec![],
        }
    }

    #[test]
    fn gather_paths_post_order() {
        let stage = sample_stage();
        let mut paths = Vec::new();
        assert!(gather_objects_paths(&stage.root, &mut paths));
        assert_eq!(paths, vec!["/World/Cube", "/World", "/Dome", "/"]);
    }

    #[test]
    fn import_flow_scales_and_creates_objects() {
        let params = ImportParams {
            scale: 2.0,
            set_frame_range: true,
            create_collection: true,
            ..Default::default()
        };
        let (ok, job) = usd_import("/tmp/model.usdc", params, Some(sample_stage()), 0.0);
        assert!(ok);
        assert!((job.scene_scale - 0.02).abs() < 1e-6);
        assert_eq!(job.readers.len(), 3);
        assert!(job.readers.iter().all(|r| r.data_read && r.object_name.is_some()));
        assert_eq!(job.frame_range, Some((1, 48)));
        assert_eq!(job.collection_created.as_deref(), Some("model"));
        assert!(job.cache_file.is_some());
    }

    #[test]
    fn import_failure_sets_archive_error() {
        let (ok, job) = usd_import("/tmp/missing.usdc", ImportParams::default(), None, 0.0);
        assert!(!ok);
        assert_eq!(job.error_code, USD_ARCHIVE_FAIL);
    }

    #[test]
    fn cache_reader_handle_api() {
        let (mut handle, paths) = usd_create_handle(Some(sample_stage()), true).unwrap();
        assert!(paths.contains(&"/World/Cube".to_string()));
        let opened = cache_reader_open_usd_object(&mut handle, "/World/Cube");
        assert_eq!(opened.as_deref(), Some("/World/Cube"));
        assert!(get_usd_reader(&mut handle, "/World/Cube").is_some());
        assert!(get_usd_reader(&mut handle, "/Nope").is_none());
        assert_eq!(handle.error, "Invalid object: verify object path");
        assert_eq!(
            create_mesh_read_params(1.5, MOD_MESHSEQ_READ_ALL).read_flags,
            47
        );
        assert!(usd_cache_reader_free(&mut handle) || handle.ref_count == 1);
    }

    #[test]
    fn transform_composition() {
        let mut reader = PrimReader {
            local_transform: IDENTITY,
            parent_inverse: IDENTITY,
            ..Default::default()
        };
        reader.local_transform[0][3] = 1.0;
        let mut parent = IDENTITY;
        parent[1][3] = 2.0;
        let world = usd_get_transform(Some(&reader), Some(parent), IDENTITY).unwrap();
        assert_eq!(world[0][3], 1.0);
        assert_eq!(world[1][3], 2.0);
        assert!(usd_get_transform(None, None, IDENTITY).is_none());
    }
}

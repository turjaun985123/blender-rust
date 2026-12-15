//! Rust equivalent of upstream Blender file `source/blender/io/alembic/intern/alembic_capi.cc`.
//! Self-contained stand-in records; no copied upstream code.
pub const ORIGINAL_PATH: &str = "source/blender/io/alembic/intern/alembic_capi.cc";
pub const ORIGINAL_LINES: u32 = 997;
pub const STATUS: &str = "written-partial: Alembic library, reader subclasses, keyframing and window-manager jobs behind AlembicProvider trait; archive walking, import job flow and cache-reader entry points preserved";

pub const CACHEFILE_LAYER_HIDDEN: i32 = 1 << 0;
pub const ABC_NO_ERROR: i8 = 0;
pub const ABC_ARCHIVE_FAIL: i8 = 1;
pub type Mat4 = [[f32; 4]; 4];
pub const MAT4_IDENTITY: Mat4 = [
    [1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0],
];
pub fn mul_m4(a: &Mat4, b: &Mat4) -> Mat4 {
    // Column-major product a * b.
    let mut out = [[0.0f32; 4]; 4];
    for col in 0..4 {
        for row in 0..4 {
            out[col][row] = (0..4).map(|k| a[k][row] * b[col][k]).sum();
        }
    }
    out
}
fn basename(path: &str) -> &str {
    path.trim_end_matches('/').rsplit('/').next().unwrap_or(path)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AbcSchema {
    Xform, PolyMesh, SubD, NuPatch, Camera, Points, Curves,
    Material, Light, FaceSet, Unsupported(String),
}
/// Stand-in Alembic IObject.
#[derive(Clone, Debug)]
pub struct AbcNode {
    pub name: String,
    pub full_name: String,
    pub schema: AbcSchema,
    pub valid: bool,
    pub has_parent: bool,
    pub has_locator_property: bool,
    pub children: Vec<AbcNode>,
}
impl AbcNode {
    pub fn new(name: &str, full_name: &str, schema: AbcSchema) -> Self {
        Self {
            name: name.into(), full_name: full_name.into(), schema,
            valid: true, has_parent: true, has_locator_property: false,
            children: Vec::new(),
        }
    }
    pub fn child(&self, name: &str) -> Option<&AbcNode> {
        self.children.iter().find(|c| c.name == name)
    }
}
#[derive(Clone, Copy, Debug, Default)]
pub struct TimeInfo {
    pub valid: bool,
    pub min_time: f64,
    pub max_time: f64,
}
#[derive(Clone, Debug)]
pub struct Archive {
    pub top: AbcNode,
    pub valid: bool,
    pub blender_archive_version_prior_44: bool,
    pub time_info: TimeInfo,
}
#[derive(Clone, Debug, Default)]
pub struct ImportSettings {
    pub scale: f32,
    pub is_sequence: bool,
    pub set_frame_range: bool,
    pub sequence_min_frame: i32,
    pub sequence_max_frame: i32,
    pub validate_meshes: bool,
    pub always_add_cache_reader: bool,
    pub blender_archive_version_prior_44: bool,
    pub cache_file: Option<u64>,
    pub cache_file_object_paths: Vec<String>,
}
#[derive(Clone, Debug)]
pub struct AlembicArchiveData {
    pub archive: Archive,
    pub settings: ImportSettings,
}
pub type CacheArchiveHandle = Box<AlembicArchiveData>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReaderKind { Empty, Mesh, SubD, Nurbs, Camera, Points, Curve }
#[derive(Clone, Debug)]
pub struct AbcObjectReader {
    pub name: String,
    pub full_name: String,
    pub kind: ReaderKind,
    pub parent_reader: Option<usize>,
    pub refcount: i32,
    pub object: Option<u64>,
    pub valid: bool,
    pub inherits_xform: bool,
    pub has_visibility_keyframes: bool,
    pub object_hidden_viewport: bool,
}
impl AbcObjectReader {
    pub fn incref(&mut self) { self.refcount += 1; }
    pub fn decref(&mut self) { self.refcount -= 1; }
}

/// Alembic library and Blender-side operations upstream calls directly.
pub trait AlembicProvider {
    fn library_version(&self) -> i32;
    /// ArchiveReader::get over the given (override-first) filepaths.
    fn open_archive(&mut self, filepaths: &[String]) -> Option<Archive>;
    fn create_cache_file(&mut self, name: &str) -> u64;
    fn read_object_data(&mut self, reader: &AbcObjectReader);
    fn read_visibility(&mut self, reader: &AbcObjectReader);
    fn create_keyframes(&mut self, readers: &[AbcObjectReader], time_info: TimeInfo);
    fn setup_object_transform(&mut self, reader: &AbcObjectReader, time: f64);
    fn set_object_parent(&mut self, object: Option<u64>, parent: Option<u64>);
    fn delete_object(&mut self, object: u64);
    fn read_matrix(&mut self, reader: &AbcObjectReader, time: f64, scale: f32) -> (Mat4, bool);
    fn accepts_object_type(&mut self, reader: &AbcObjectReader, object: u64) -> Result<(), String>;
    fn read_geometry(&mut self, reader: &AbcObjectReader, params: &AbcReadParams);
    fn topology_changed(&mut self, reader: &AbcObjectReader, time: f64) -> bool;
    fn report_error(&mut self, message: &str);
    fn report_warning(&mut self, message: &str);
}

fn add_object_path(object_paths: &mut Vec<String>, object: &AbcNode) {
    // No deduplication; callers ensure unique paths.
    object_paths.push(object.full_name.clone());
}

/// Collect importable object paths. Returns whether this object
/// claims its parent as part of itself (data schemas do; transforms
/// never do). Keep in sync with `visit_object`. NURBS is disabled
/// upstream (USE_NURBS off), so NuPatch yields no path.
pub fn gather_objects_paths(object: &AbcNode, object_paths: &mut Vec<String>) -> bool {
    if !object.valid { return false; }
    let mut children_claiming = 0usize;
    for child in &object.children {
        if gather_objects_paths(child, object_paths) { children_claiming += 1; }
    }
    let (get_path, parent_is_part) = if !object.has_parent {
        (false, false) // The root itself is not imported.
    } else if object.schema == AbcSchema::Xform {
        let get = object.has_locator_property || children_claiming == 0;
        (get, false)
    } else {
        let get = matches!(
            object.schema,
            AbcSchema::PolyMesh | AbcSchema::SubD | AbcSchema::Camera
                | AbcSchema::Points | AbcSchema::Curves
        );
        (get, get)
    };
    if get_path { add_object_path(object_paths, object); }
    parent_is_part
}

#[derive(Clone, Debug)]
pub struct CacheFileLayer {
    pub filepath: String,
    pub flag: i32,
}
pub fn abc_create_handle<P: AlembicProvider>(
    provider: &mut P,
    filepath: &str,
    layers: &[CacheFileLayer],
    object_paths: Option<&mut Vec<String>>,
) -> Option<CacheArchiveHandle> {
    let mut filepaths = vec![filepath.to_string()];
    for layer in layers {
        if layer.flag & CACHEFILE_LAYER_HIDDEN == 0 {
            filepaths.push(layer.filepath.clone());
        }
    }
    // Overriding archives come first.
    filepaths.reverse();
    let archive = provider.open_archive(&filepaths)?;
    if !archive.valid { return None; }
    if let Some(paths) = object_paths {
        gather_objects_paths(&archive.top, paths);
    }
    Some(Box::new(AlembicArchiveData { archive, settings: ImportSettings::default() }))
}
pub fn abc_free_handle(handle: CacheArchiveHandle) { drop(handle); }
pub fn abc_get_version<P: AlembicProvider>(provider: &P) -> i32 {
    provider.library_version()
}
pub fn find_iobject<'a>(object: &'a AbcNode, path: &str) -> Option<&'a AbcNode> {
    if !object.valid { return None; }
    let mut current = object;
    for token in path.split('/') {
        if token.is_empty() { continue; }
        current = current.child(token)?;
    }
    Some(current)
}

/// Create readers for an object and its children. Returns whether
/// this object claims its parent, plus its reader index if any.
/// `assign_as_parent` collects readers still needing a parent.
/// Keep in sync with `gather_objects_paths`.
pub fn visit_object(
    object: &AbcNode,
    readers: &mut Vec<AbcObjectReader>,
    settings: &mut ImportSettings,
    assign_as_parent: &mut Vec<usize>,
    log: &mut Vec<String>,
) -> (bool, Option<usize>) {
    if !object.valid {
        log.push(format!(
            "  - {}: object is invalid, skipping it and all its children.", object.full_name));
        return (false, None);
    }
    let mut claiming: Vec<usize> = Vec::new();
    let mut nonclaiming: Vec<usize> = Vec::new();
    let mut child_assign: Vec<usize> = Vec::new();
    for child in &object.children {
        let (claims, reader) = visit_object(child, readers, settings, &mut child_assign, log);
        match reader {
            None => debug_assert!(!claims),
            Some(index) => {
                if claims { claiming.push(index); } else { nonclaiming.push(index); }
            }
        }
    }
    let mut kind = None;
    let mut parent_is_part = false;
    if !object.has_parent {
        // Root: not imported.
    } else {
        match &object.schema {
            AbcSchema::Xform => {
                // Locator xforms and xforms with no claiming child
                // become Empties; otherwise the child data reader
                // represents the object.
                if object.has_locator_property || claiming.is_empty() {
                    kind = Some(ReaderKind::Empty);
                }
            }
            AbcSchema::PolyMesh => { kind = Some(ReaderKind::Mesh); parent_is_part = true; }
            AbcSchema::SubD => { kind = Some(ReaderKind::SubD); parent_is_part = true; }
            AbcSchema::NuPatch => {
                // Disabled upstream: cyclic NURBS import crashes.
            }
            AbcSchema::Camera => { kind = Some(ReaderKind::Camera); parent_is_part = true; }
            AbcSchema::Points => { kind = Some(ReaderKind::Points); parent_is_part = true; }
            AbcSchema::Material | AbcSchema::Light | AbcSchema::FaceSet => {
                // Materials/lights pass; face sets handled by mesh reader.
            }
            AbcSchema::Curves => { kind = Some(ReaderKind::Curve); parent_is_part = true; }
            AbcSchema::Unsupported(title) => {
                log.push(format!(
                    "Alembic object {} is of unsupported schema type '{}'",
                    object.full_name, title));
            }
        }
    }
    let reader_index = kind.map(|kind| {
        debug_assert!(claiming.is_empty());
        readers.push(AbcObjectReader {
            name: object.name.clone(),
            full_name: object.full_name.clone(),
            kind,
            parent_reader: None,
            refcount: 1,
            object: None,
            valid: true,
            inherits_xform: true,
            has_visibility_keyframes: false,
            object_hidden_viewport: false,
        });
        let index = readers.len() - 1;
        add_object_path(&mut settings.cache_file_object_paths, object);
        for child in nonclaiming.iter().chain(child_assign.iter()) {
            readers[*child].parent_reader = Some(index);
        }
        index
    });
    if reader_index.is_none() && object.has_parent {
        if let Some(&first_claiming) = claiming.first() {
            // First claiming child parents the non-claiming children;
            // claiming children delegate to our parent.
            for child in nonclaiming.iter().chain(child_assign.iter()) {
                readers[*child].parent_reader = Some(first_claiming);
            }
            assign_as_parent.extend_from_slice(&claiming);
        } else {
            assign_as_parent.extend_from_slice(&claiming);
            assign_as_parent.extend_from_slice(&nonclaiming);
            assign_as_parent.extend_from_slice(&child_assign);
        }
    }
    (parent_is_part, reader_index)
}

#[derive(Clone, Debug, Default)]
pub struct SceneRecord {
    pub frame_start: i32,
    pub frame_end: i32,
    pub frame_current: i32,
    pub frames_per_second: f64,
}
#[derive(Debug)]
pub struct ImportJobData {
    pub settings: ImportSettings,
    pub archives: Vec<Archive>,
    pub readers: Vec<AbcObjectReader>,
    pub paths: Vec<String>,
    pub min_time: f64,
    pub max_time: f64,
    pub progress: f32,
    pub do_update: bool,
    pub error_code: i8,
    pub was_cancelled: bool,
    pub import_ok: bool,
    pub is_background_job: bool,
    pub is_break: bool,
    pub log: Vec<String>,
}
impl Default for ImportJobData {
    fn default() -> Self {
        Self {
            settings: ImportSettings::default(), archives: Vec::new(),
            readers: Vec::new(), paths: Vec::new(),
            min_time: f64::MAX, max_time: -f64::MAX,
            progress: 0.0, do_update: false, error_code: ABC_NO_ERROR,
            was_cancelled: false, import_ok: false, is_background_job: false,
            is_break: false, log: Vec::new(),
        }
    }
}
pub fn sort_readers(readers: &mut [AbcObjectReader]) {
    readers.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
}

pub fn import_file<P: AlembicProvider>(
    provider: &mut P, data: &mut ImportJobData, filepath: &str, progress_factor: f32,
) {
    let Some(archive) = provider.open_archive(&[filepath.to_string()]) else {
        data.error_code = ABC_ARCHIVE_FAIL;
        return;
    };
    if !archive.valid {
        data.error_code = ABC_ARCHIVE_FAIL;
        return;
    }
    let cache_file = provider.create_cache_file(basename(filepath));
    data.settings.cache_file = Some(cache_file);
    data.settings.blender_archive_version_prior_44 =
        archive.blender_archive_version_prior_44;
    let time_info = archive.time_info;
    let top = archive.top.clone();
    data.archives.push(archive);
    data.do_update = true;
    data.progress += 0.05 * progress_factor;

    let mut assign_as_parent = Vec::new();
    let mut readers = Vec::new();
    let mut log = Vec::new();
    visit_object(&top, &mut readers, &mut data.settings, &mut assign_as_parent, &mut log);
    data.log.extend(log);
    debug_assert!(assign_as_parent.is_empty());
    if data.is_break {
        data.was_cancelled = true;
        data.readers.extend(readers);
        return;
    }
    data.do_update = true;
    data.progress += 0.05 * progress_factor;

    // Sorted by name: creating many objects is faster that way.
    sort_readers(&mut readers);
    let size = readers.len() as f32;
    let read_step = if size > 0.0 { 0.6 / size * progress_factor } else { 0.0 };
    for reader in &readers {
        if reader.valid {
            provider.read_object_data(reader);
            provider.read_visibility(reader);
        } else {
            data.log.push(format!(
                "Object {} in Alembic file {} is invalid.", reader.name, filepath));
        }
        data.progress += read_step;
        data.do_update = true;
        if data.is_break {
            data.was_cancelled = true;
            data.readers.extend(readers);
            return;
        }
    }
    if time_info.valid {
        data.min_time = data.min_time.min(time_info.min_time);
        data.max_time = data.max_time.max(time_info.max_time);
        let valid: Vec<AbcObjectReader> =
            readers.iter().filter(|r| r.valid).cloned().collect();
        provider.create_keyframes(&valid, time_info);
    }
    // Parenthood.
    let parents: Vec<Option<u64>> = readers.iter().map(|reader| {
        match reader.parent_reader {
            Some(parent) if reader.inherits_xform => readers[parent].object,
            _ => None,
        }
    }).collect();
    for (reader, parent) in readers.iter().zip(parents) {
        provider.set_object_parent(reader.object, parent);
    }
    let setup_step = if size > 0.0 { 0.3 / size * progress_factor } else { 0.0 };
    for reader in &readers {
        provider.setup_object_transform(reader, 0.0);
        data.progress += setup_step;
        data.do_update = true;
        if data.is_break {
            data.was_cancelled = true;
            data.readers.extend(readers);
            return;
        }
    }
    data.readers.extend(readers);
}

pub fn set_frame_range(data: &ImportJobData, scene: &mut SceneRecord) {
    if !data.settings.set_frame_range { return; }
    if data.settings.is_sequence {
        scene.frame_start = data.settings.sequence_min_frame;
        scene.frame_end = data.settings.sequence_max_frame;
        scene.frame_current = scene.frame_start;
    } else if data.min_time < data.max_time {
        scene.frame_start = (data.min_time * scene.frames_per_second).round() as i32;
        scene.frame_end = (data.max_time * scene.frames_per_second).round() as i32;
        scene.frame_current = scene.frame_start;
    }
}
pub fn import_startjob<P: AlembicProvider>(
    provider: &mut P, data: &mut ImportJobData, scene: &mut SceneRecord,
) {
    let factor = 1.0 / data.paths.len().max(1) as f32;
    for (index, path) in data.paths.clone().iter().enumerate() {
        import_file(provider, data, path, factor);
        if data.is_break || data.was_cancelled {
            data.was_cancelled = true;
            return;
        }
        data.progress = (index + 1) as f32 * factor;
    }
    set_frame_range(data, scene);
}
/// End of job: delete objects on cancellation, otherwise instantiate
/// them in the active collection (provider-side), then release
/// readers and report the outcome.
pub fn import_endjob<P: AlembicProvider>(provider: &mut P, data: &mut ImportJobData) {
    if data.was_cancelled {
        for reader in &data.readers {
            if let Some(object) = reader.object {
                provider.delete_object(object);
            }
        }
    }
    for reader in &mut data.readers {
        reader.decref();
    }
    data.readers.retain(|r| r.refcount > 0);
    match data.error_code {
        ABC_ARCHIVE_FAIL => {
            provider.report_error(
                "Could not open Alembic archive for reading, see console for detail");
        }
        _ => {
            data.import_ok = !data.was_cancelled;
        }
    }
    data.log.push("Alembic import took (duration reported upstream)".into());
}
pub fn import_freejob(data: ImportJobData) { drop(data); }

#[derive(Clone, Debug, Default)]
pub struct AlembicImportParams {
    pub paths: Vec<String>,
    pub global_scale: f32,
    pub is_sequence: bool,
    pub set_frame_range: bool,
    pub sequence_min_frame: i32,
    pub sequence_max_frame: i32,
    pub validate_meshes: bool,
    pub always_add_cache_reader: bool,
}
/// Background jobs are queued upstream (timer 0.1s, progress job)
/// and this returns false immediately; foreground runs inline.
pub fn abc_import<P: AlembicProvider>(
    provider: &mut P,
    params: &AlembicImportParams,
    as_background_job: bool,
    scene: &mut SceneRecord,
) -> bool {
    let mut job = ImportJobData {
        paths: params.paths.clone(),
        is_background_job: as_background_job,
        ..ImportJobData::default()
    };
    job.settings.scale = params.global_scale;
    job.settings.is_sequence = params.is_sequence;
    job.settings.set_frame_range = params.set_frame_range;
    job.settings.sequence_min_frame = params.sequence_min_frame;
    job.settings.sequence_max_frame = params.sequence_max_frame;
    job.settings.validate_meshes = params.validate_meshes;
    job.settings.always_add_cache_reader = params.always_add_cache_reader;
    if as_background_job {
        // Queued with the window manager upstream; not run here.
        return false;
    }
    import_startjob(provider, &mut job, scene);
    import_endjob(provider, &mut job);
    let import_ok = job.import_ok;
    import_freejob(job);
    import_ok
}

/// World matrix for a cache reader: local matrix, composed with the
/// parent matrix and parent-inverse when parented.
pub fn abc_get_transform<P: AlembicProvider>(
    provider: &mut P,
    reader: Option<&AbcObjectReader>,
    parent_matrix: Option<Mat4>,
    parent_inverse: Mat4,
    time: f64,
    scale: f32,
) -> Option<Mat4> {
    let reader = reader?;
    let (local, _is_constant) = provider.read_matrix(reader, time, scale);
    match parent_matrix {
        None => Some(local),
        Some(parent) => Some(mul_m4(&mul_m4(&parent, &parent_inverse), &local)),
    }
}
fn get_abc_reader<'a, P: AlembicProvider>(
    provider: &mut P, reader: &'a AbcObjectReader, object: u64,
) -> Result<&'a AbcObjectReader, String> {
    if !reader.valid {
        return Err("Invalid object: verify object path".into());
    }
    provider.accepts_object_type(reader, object)?;
    Ok(reader)
}
/// Floor sample selection, for non-interpolating properties.
pub fn sample_selector_for_time(time: f64) -> (f64, &'static str) {
    (time, "kFloorIndex")
}
#[derive(Clone, Debug, Default)]
pub struct AbcReadParams {
    pub time: f64,
    pub read_flags: i32,
    pub velocity_name: Option<String>,
    pub velocity_scale: f32,
}
pub fn abc_read_geometry<P: AlembicProvider>(
    provider: &mut P, reader: &AbcObjectReader, object: u64, params: &AbcReadParams,
) -> Result<(), String> {
    let reader = get_abc_reader(provider, reader, object)?;
    let _selector = sample_selector_for_time(params.time);
    provider.read_geometry(reader, params);
    Ok(())
}
pub fn abc_mesh_topology_changed<P: AlembicProvider>(
    provider: &mut P, reader: &AbcObjectReader, object: u64, time: f64,
) -> bool {
    match get_abc_reader(provider, reader, object) {
        Ok(reader) => provider.topology_changed(reader, time),
        Err(_) => false,
    }
}
/// Decrement refcount; returns true when the reader should be freed.
pub fn abc_cache_reader_free(reader: &mut AbcObjectReader) -> bool {
    reader.decref();
    reader.refcount == 0
}
fn create_reader(object: &AbcNode) -> Option<AbcObjectReader> {
    let kind = match object.schema {
        AbcSchema::Xform => ReaderKind::Empty,
        AbcSchema::PolyMesh => ReaderKind::Mesh,
        AbcSchema::SubD => ReaderKind::SubD,
        AbcSchema::Camera => ReaderKind::Camera,
        AbcSchema::Points => ReaderKind::Points,
        AbcSchema::Curves => ReaderKind::Curve,
        _ => return None,
    };
    Some(AbcObjectReader {
        name: object.name.clone(), full_name: object.full_name.clone(), kind,
        parent_reader: None, refcount: 0, object: None, valid: object.valid,
        inherits_xform: true, has_visibility_keyframes: false,
        object_hidden_viewport: false,
    })
}
/// Open (or replace) the cache reader for an object path. Empty path
/// or invalid archive keeps the existing reader.
pub fn cache_reader_open_alembic_object(
    handle: Option<&mut AlembicArchiveData>,
    reader: Option<AbcObjectReader>,
    object: u64,
    object_path: &str,
    is_sequence: bool,
) -> Option<AbcObjectReader> {
    if object_path.is_empty() { return reader; }
    let handle = match handle {
        Some(handle) if handle.archive.valid => handle,
        _ => return reader,
    };
    let iobject = find_iobject(&handle.archive.top, object_path)?.clone();
    if let Some(mut old) = reader {
        abc_cache_reader_free(&mut old);
    }
    handle.settings.is_sequence = is_sequence;
    handle.settings.blender_archive_version_prior_44 =
        handle.archive.blender_archive_version_prior_44;
    let mut abc_reader = create_reader(&iobject)?;
    abc_reader.object = Some(object);
    abc_reader.incref();
    Some(abc_reader)
}
